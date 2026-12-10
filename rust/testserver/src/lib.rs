//! A tiny canned-reply HTTP/1.1 server for tests. Standard library only.
//!
//! Each route answers once, in order: a request is served by the first unused route whose method is equal and whose
//! `path` is a prefix of the request path (query included). Unmatched requests get 404. Every reply closes the
//! connection. Every request is recorded, header names lowercased. The text `{base}` in a reply's header values and
//! body is replaced by the server's own base URL (for Link headers and upload URLs that point back at it).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Debug)]
pub struct Canned {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Canned {
    pub fn new(method: &str, path: &str, status: u16) -> Canned {
        Canned {
            method: method.to_string(),
            path: path.to_string(),
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Canned {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Canned {
        self.body = body.into();
        self
    }
}

#[derive(Clone, Debug)]
pub struct Recorded {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Recorded {
    /// The first value of a header (name in any case).
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }
}

pub struct TestServer {
    host: String,
    port: u16,
    requests: Arc<Mutex<Vec<Recorded>>>,
}

type Routes = Arc<Mutex<Vec<(Canned, bool)>>>;

impl TestServer {
    /// Binds `host:0` (`"127.0.0.1"` or `"localhost"`) and serves `routes` on a background thread.
    pub fn start(host: &str, routes: Vec<Canned>) -> TestServer {
        let listener = TcpListener::bind((host, 0)).expect("bind test server");
        let port = listener.local_addr().unwrap().port();
        let requests: Arc<Mutex<Vec<Recorded>>> = Arc::default();
        let routes: Routes = Arc::new(Mutex::new(routes.into_iter().map(|r| (r, false)).collect()));
        let recs = requests.clone();
        let base = format!("http://{host}:{port}");
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (routes, recs, base) = (routes.clone(), recs.clone(), base.clone());
                thread::spawn(move || serve(stream, &routes, &recs, &base));
            }
        });
        TestServer {
            host: host.to_string(),
            port,
            requests,
        }
    }

    /// For example `http://127.0.0.1:41234`.
    pub fn base(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn requests(&self) -> Vec<Recorded> {
        self.requests.lock().unwrap().clone()
    }
}

fn serve(stream: TcpStream, routes: &Routes, recs: &Mutex<Vec<Recorded>>, base: &str) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" {
            break;
        }
        if let Some((k, v)) = h.trim_end().split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let get = |n: &str| headers.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
    let chunked = get("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked"));
    let mut body = vec![
        0u8;
        get("content-length")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    ];
    if !chunked {
        let _ = reader.read_exact(&mut body);
    }
    recs.lock().unwrap().push(Recorded {
        method: method.clone(),
        path: path.clone(),
        headers,
        body,
    });
    let reply = if chunked {
        Canned::new("", "", 501).body("chunked request bodies are not supported by testserver")
    } else {
        let mut routes = routes.lock().unwrap();
        match routes
            .iter_mut()
            .find(|(r, used)| !*used && r.method == method && path.starts_with(&r.path))
        {
            Some((r, used)) => {
                *used = true;
                r.clone()
            }
            None => Canned::new("", "", 404).body(format!("no route for {method} {path}")),
        }
    };
    let reply = Canned {
        headers: reply
            .headers
            .iter()
            .map(|(k, v)| (k.clone(), v.replace("{base}", base)))
            .collect(),
        body: String::from_utf8(reply.body.clone())
            .map(|b| b.replace("{base}", base).into_bytes())
            .unwrap_or(reply.body.clone()),
        ..reply
    };
    let mut out = format!("HTTP/1.1 {} X\r\nConnection: close\r\n", reply.status);
    if !reply
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-length"))
    {
        out.push_str(&format!("Content-Length: {}\r\n", reply.body.len()));
    }
    for (k, v) in &reply.headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    out.push_str("\r\n");
    let mut stream = stream;
    let _ = stream.write_all(out.as_bytes());
    let _ = stream.write_all(&reply.body);
    let _ = stream.flush();
}
