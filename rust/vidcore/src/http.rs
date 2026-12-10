//! Web requests. Every request names the key it wants; the key is attached only where [`KeyRules`] allows it, and
//! redirects are followed here, hop by hop, so a key never follows a redirect to another host.

use crate::secrets::{KeyError, KeyRules};
use reqwest::blocking::{Body, Client, Response};
use reqwest::header::{
    CONTENT_LENGTH, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, LOCATION, RETRY_AFTER,
};
use reqwest::{Method, Url};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const MAX_REDIRECTS: usize = 10;

#[derive(Debug, Clone)]
pub struct HttpOptions {
    pub retries: u32,
    pub backoff: Duration,
    pub timeout: Duration,
}

impl Default for HttpOptions {
    fn default() -> Self {
        HttpOptions {
            retries: 3,
            backoff: Duration::from_secs(1),
            timeout: Duration::from_secs(300),
        }
    }
}

/// Every string in it has passed through [`KeyRules::redact`].
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("{0}")]
    Key(#[from] KeyError),
    #[error("HTTP {status} from {url}: {body}")]
    Status {
        status: u16,
        url: String,
        body: String,
    },
    #[error("network error: {0}")]
    Network(String),
    #[error("file error: {0}")]
    Io(String),
    #[error("bad URL: {0}")]
    BadUrl(String),
    #[error("bad JSON: {0}")]
    Json(String),
    #[error("bad header: {0}")]
    BadHeader(String),
}

pub enum ReqBody {
    Bytes(Vec<u8>),
    File {
        path: PathBuf,
        offset: u64,
        len: u64,
    },
}

pub struct Req {
    method: Method,
    url: Url,
    key: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<ReqBody>,
    timeout: Option<Duration>,
    error: Option<HttpError>,
}

impl Req {
    pub fn new(method: Method, url: Url) -> Req {
        Req {
            method,
            url,
            key: None,
            headers: Vec::new(),
            body: None,
            timeout: None,
            error: None,
        }
    }

    fn parse(method: Method, url: &str) -> Result<Req, HttpError> {
        let url = Url::parse(url).map_err(|e| HttpError::BadUrl(format!("{e}")))?;
        Ok(Req::new(method, url))
    }

    pub fn get(url: &str) -> Result<Req, HttpError> {
        Req::parse(Method::GET, url)
    }

    pub fn post(url: &str) -> Result<Req, HttpError> {
        Req::parse(Method::POST, url)
    }

    pub fn put(url: &str) -> Result<Req, HttpError> {
        Req::parse(Method::PUT, url)
    }

    /// Asks for the key named `env` (an environment variable name) to be attached.
    pub fn key(mut self, env: &str) -> Req {
        self.key = Some(env.to_string());
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Req {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn json(mut self, v: &impl serde::Serialize) -> Req {
        match serde_json::to_vec(v) {
            Ok(b) => self.bytes("application/json", b),
            Err(e) => {
                self.error = Some(HttpError::Json(e.to_string()));
                self
            }
        }
    }

    pub fn bytes(mut self, content_type: &str, b: Vec<u8>) -> Req {
        self.headers
            .push(("content-type".to_string(), content_type.to_string()));
        self.body = Some(ReqBody::Bytes(b));
        self
    }

    /// Sends `len` bytes of the file at `path`, starting at `offset`.
    pub fn file_part(mut self, path: &Path, offset: u64, len: u64) -> Req {
        self.body = Some(ReqBody::File {
            path: path.to_path_buf(),
            offset,
            len,
        });
        self
    }

    pub fn timeout(mut self, d: Duration) -> Req {
        self.timeout = Some(d);
        self
    }
}

pub struct Http {
    client: Client,
    keys: Arc<KeyRules>,
    opts: HttpOptions,
}

impl Http {
    pub fn new(keys: KeyRules) -> Result<Http, HttpError> {
        Http::with_options(keys, HttpOptions::default())
    }

    pub fn with_options(keys: KeyRules, opts: HttpOptions) -> Result<Http, HttpError> {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("vid/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(30))
            .timeout(opts.timeout)
            .build()
            .map_err(|e| HttpError::Network(keys.redact(&e.to_string())))?;
        Ok(Http {
            client,
            keys: Arc::new(keys),
            opts,
        })
    }

    pub fn keys(&self) -> &KeyRules {
        &self.keys
    }

    /// Sends `make()` and saves a 2xx body to `dest` (see [`Resp::save_to`]). A body that is cut off is fetched again
    /// from the start, up to `retries` more times with the same backoff as [`Http::send`].
    pub fn download_to(&self, make: impl Fn() -> Req, dest: &Path) -> Result<u64, HttpError> {
        let mut attempt = 0;
        loop {
            match self.send(make())?.ok()?.save_to(dest) {
                Err(HttpError::Network(_)) if attempt < self.opts.retries => {
                    std::thread::sleep(self.opts.backoff * 2u32.pow(attempt));
                    attempt += 1;
                }
                result => return result,
            }
        }
    }

    /// Sends the request, following redirects. Any status is returned; use [`Resp::ok`] to turn non-2xx into an error.
    pub fn send(&self, req: Req) -> Result<Resp, HttpError> {
        if let Some(e) = req.error {
            return Err(e);
        }
        let mut headers = HeaderMap::new();
        for (k, v) in &req.headers {
            let name = HeaderName::from_bytes(k.as_bytes())
                .map_err(|_| HttpError::BadHeader(k.clone()))?;
            let value = HeaderValue::from_str(v).map_err(|_| HttpError::BadHeader(k.clone()))?;
            headers.insert(name, value);
        }
        let (mut method, mut url, mut body) = (req.method, req.url, req.body);
        // The first hop must be allowed to carry the key; later hops carry it only if they are allowed too.
        let mut auth = match &req.key {
            Some(env) => Some(self.keys.auth_header(env, &url)?),
            None => None,
        };
        for _ in 0..=MAX_REDIRECTS {
            let resp = self.send_retrying(
                &method,
                &url,
                &headers,
                auth.as_ref(),
                body.as_ref(),
                req.timeout,
            )?;
            let status = resp.status().as_u16();
            if !matches!(status, 301 | 302 | 303 | 307 | 308) {
                return Ok(Resp {
                    status,
                    url,
                    inner: resp,
                    keys: self.keys.clone(),
                });
            }
            let loc = resp
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| HttpError::Network(format!("redirect {status} without Location")))?;
            url = url.join(loc).map_err(|e| {
                HttpError::BadUrl(self.keys.redact(&format!("redirect to {loc}: {e}")))
            })?;
            if status == 303 {
                method = Method::GET;
                body = None;
                headers.remove(CONTENT_TYPE);
            }
            auth = match &req.key {
                Some(env) if self.keys.allowed(env, &url) => {
                    Some(self.keys.auth_header(env, &url)?)
                }
                _ => None,
            };
        }
        Err(HttpError::Network(format!(
            "more than {MAX_REDIRECTS} redirects"
        )))
    }

    fn send_retrying(
        &self,
        method: &Method,
        url: &Url,
        headers: &HeaderMap,
        auth: Option<&(HeaderName, HeaderValue)>,
        body: Option<&ReqBody>,
        timeout: Option<Duration>,
    ) -> Result<Response, HttpError> {
        let retries = if matches!(*method, Method::GET | Method::HEAD) {
            self.opts.retries
        } else {
            0
        };
        let mut attempt = 0;
        loop {
            let mut rb = self
                .client
                .request(method.clone(), url.clone())
                .headers(headers.clone());
            if let Some((name, value)) = auth {
                rb = rb.header(name.clone(), value.clone());
            }
            if let Some(t) = timeout {
                rb = rb.timeout(t);
            }
            if let Some(b) = body {
                rb = rb.body(make_body(b)?);
            }
            let result = rb.send();
            let wait = match &result {
                Ok(r) if matches!(r.status().as_u16(), 429 | 500 | 502 | 503 | 504) => {
                    Some(retry_after(r.headers()).unwrap_or(self.opts.backoff * 2u32.pow(attempt)))
                }
                Ok(_) => None,
                Err(_) => Some(self.opts.backoff * 2u32.pow(attempt)),
            };
            match wait {
                Some(w) if attempt < retries => {
                    std::thread::sleep(w);
                    attempt += 1;
                }
                _ => {
                    return result
                        .map_err(|e| HttpError::Network(self.keys.redact(&e.to_string())));
                }
            }
        }
    }
}

fn retry_after(h: &HeaderMap) -> Option<Duration> {
    let secs: u64 = h.get(RETRY_AFTER)?.to_str().ok()?.trim().parse().ok()?;
    Some(Duration::from_secs(secs.min(30)))
}

fn make_body(b: &ReqBody) -> Result<Body, HttpError> {
    match b {
        ReqBody::Bytes(v) => Ok(Body::from(v.clone())),
        ReqBody::File { path, offset, len } => {
            let mut f =
                File::open(path).map_err(|e| HttpError::Io(format!("{}: {e}", path.display())))?;
            f.seek(SeekFrom::Start(*offset))
                .map_err(|e| HttpError::Io(format!("{}: {e}", path.display())))?;
            Ok(Body::sized(f.take(*len), *len))
        }
    }
}

pub struct Resp {
    status: u16,
    url: Url,
    inner: Response,
    keys: Arc<KeyRules>,
}

impl Resp {
    pub fn status(&self) -> u16 {
        self.status
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn header(&self, name: &str) -> Option<String> {
        self.inner
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
    }

    /// Turns a non-2xx status into [`HttpError::Status`], with the URL's query removed and the body redacted, then cut
    /// to its first 300 bytes. Redacting first means a key that crosses byte 300 cannot leave its start behind.
    pub fn ok(self) -> Result<Resp, HttpError> {
        if (200..300).contains(&self.status) {
            return Ok(self);
        }
        let mut url = self.url.clone();
        url.set_query(None);
        url.set_fragment(None);
        let keys = self.keys.clone();
        let status = self.status;
        let mut bytes = Vec::new();
        // An error page is small; 64 KiB is far more than the 300 bytes kept, so every key that reaches them is whole.
        let _ = self.inner.take(64 * 1024).read_to_end(&mut bytes);
        let mut body = keys.redact(&String::from_utf8_lossy(&bytes));
        if body.len() > 300 {
            let mut cut = 300;
            while !body.is_char_boundary(cut) {
                cut -= 1;
            }
            body.truncate(cut);
        }
        Err(HttpError::Status {
            status,
            url: keys.redact(url.as_str()),
            body,
        })
    }

    pub fn bytes(self) -> Result<Vec<u8>, HttpError> {
        let keys = self.keys.clone();
        self.inner
            .bytes()
            .map(|b| b.to_vec())
            .map_err(|e| HttpError::Network(keys.redact(&e.to_string())))
    }

    pub fn json<T: serde::de::DeserializeOwned>(self) -> Result<T, HttpError> {
        let keys = self.keys.clone();
        let b = self.bytes()?;
        serde_json::from_slice(&b).map_err(|e| HttpError::Json(keys.redact(&e.to_string())))
    }

    /// Streams the body to `<path>.part`, syncs it, then renames it to `path`. On any error the `.part` file is removed.
    pub fn save_to(self, path: &Path) -> Result<u64, HttpError> {
        let mut part = path.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let expected: Option<u64> = self
            .inner
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok());
        let keys = self.keys.clone();
        let result = (|| {
            let mut f = File::create(&part)
                .map_err(|e| HttpError::Io(format!("{}: {e}", part.display())))?;
            let mut inner = self.inner;
            let n = std::io::copy(&mut inner, &mut f)
                .map_err(|e| HttpError::Network(keys.redact(&format!("download cut off: {e}"))))?;
            if let Some(want) = expected
                && n != want
            {
                return Err(HttpError::Network(format!(
                    "download cut off: got {n} of {want} bytes"
                )));
            }
            f.flush()
                .and_then(|_| f.sync_all())
                .map_err(|e| HttpError::Io(format!("{}: {e}", part.display())))?;
            std::fs::rename(&part, path)
                .map_err(|e| HttpError::Io(format!("{}: {e}", path.display())))?;
            Ok(n)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        result
    }
}
