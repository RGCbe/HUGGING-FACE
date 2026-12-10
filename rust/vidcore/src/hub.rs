//! The owner's Hugging Face datasets over the Hub's web API: info, create, list, download, and upload (regular files
//! in the commit, large files through Git LFS). Always uses the key `HF_TOKEN` and the revision `main`; the key rules
//! keep that key on the owner's own paths.

use crate::http::{Http, HttpError, Req};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use reqwest::{Method, Url};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const HF_ENDPOINT: &str = "https://huggingface.co";
const KEY: &str = "HF_TOKEN";
const LFS_TYPE: &str = "application/vnd.git-lfs+json";
const PREUPLOAD_BATCH: usize = 256;
const LFS_BATCH: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFile {
    pub path: String,
    pub size: u64,
    /// The LFS oid (sha256 of the content) when the file is stored in LFS.
    pub sha256: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UploadItem {
    pub local: PathBuf,
    pub path_in_repo: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadReport {
    pub files: usize,
    pub lfs: usize,
    pub lfs_skipped: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum HubError {
    #[error("{0}")]
    Http(#[from] HttpError),
    #[error("{0} is not private: not uploading")]
    NotPrivate(String),
    #[error("unexpected reply from Hugging Face: {0}")]
    Protocol(String),
    #[error("file error: {0}")]
    Io(String),
}

pub struct Hub {
    http: Http,
    endpoint: Url,
}

/// Lowercase hex sha256 of a file, read in 1 MiB blocks.
pub fn sha256_file(path: &Path) -> Result<String, HubError> {
    let mut f = File::open(path).map_err(|e| io_err(path, e))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| io_err(path, e))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn io_err(path: &Path, e: std::io::Error) -> HubError {
    HubError::Io(format!("{}: {e}", path.display()))
}

fn split_repo(repo: &str) -> Result<(&str, &str), HubError> {
    match repo.split_once('/') {
        Some((owner, name)) if !owner.is_empty() && !name.is_empty() && !name.contains('/') => {
            Ok((owner, name))
        }
        _ => Err(HubError::Protocol(format!("bad dataset name {repo:?}"))),
    }
}

#[derive(Deserialize)]
struct TreeEntry {
    #[serde(rename = "type")]
    kind: String,
    path: String,
    #[serde(default)]
    size: u64,
    lfs: Option<LfsInfo>,
}

#[derive(Deserialize)]
struct LfsInfo {
    oid: String,
    size: u64,
}

#[derive(Deserialize)]
struct PreuploadReply {
    files: Vec<PreuploadFile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreuploadFile {
    path: String,
    upload_mode: String,
    #[serde(default)]
    should_ignore: bool,
}

#[derive(Deserialize)]
struct BatchReply {
    objects: Vec<BatchObject>,
}

#[derive(Deserialize)]
struct BatchObject {
    oid: String,
    actions: Option<BatchActions>,
    error: Option<Value>,
}

#[derive(Deserialize)]
struct BatchActions {
    upload: Option<LfsAction>,
    verify: Option<LfsAction>,
}

#[derive(Deserialize)]
struct LfsAction {
    href: String,
    #[serde(default)]
    header: HashMap<String, String>,
}

/// One file on its way into a commit.
struct Planned<'a> {
    item: &'a UploadItem,
    size: u64,
    lfs_oid: Option<String>,
}

impl Hub {
    pub fn new(http: Http, endpoint: Url) -> Hub {
        Hub { http, endpoint }
    }

    pub fn http(&self) -> &Http {
        &self.http
    }

    /// `endpoint` + the given path segments (each one percent-encoded) + an optional query.
    fn url(&self, segments: &[&str], query: Option<&str>) -> Url {
        let mut u = self.endpoint.clone();
        u.path_segments_mut()
            .expect("endpoint is a base URL")
            .pop_if_empty()
            .extend(
                segments
                    .iter()
                    .flat_map(|s| s.split('/'))
                    .filter(|s| !s.is_empty()),
            );
        u.set_query(query);
        u
    }

    /// `Some(private)` for an existing dataset, `None` if there is none.
    pub fn dataset_private(&self, repo: &str) -> Result<Option<bool>, HubError> {
        split_repo(repo)?;
        let r = self
            .http
            .send(Req::new(Method::GET, self.url(&["api", "datasets", repo], None)).key(KEY))?;
        if r.status() == 404 {
            return Ok(None);
        }
        let v: Value = r.ok()?.json()?;
        v["private"]
            .as_bool()
            .map(Some)
            .ok_or_else(|| HubError::Protocol(format!("no \"private\" field for {repo}")))
    }

    /// Creates the dataset as private. An existing one (409) counts as success; check it with [`Hub::dataset_private`].
    pub fn create_private_dataset(&self, repo: &str) -> Result<(), HubError> {
        let (owner, name) = split_repo(repo)?;
        let body = json!({"type": "dataset", "name": name, "organization": owner, "private": true});
        let r = self.http.send(
            Req::new(Method::POST, self.url(&["api", "repos", "create"], None))
                .key(KEY)
                .json(&body),
        )?;
        if r.status() != 409 {
            r.ok()?;
        }
        Ok(())
    }

    /// Every file under `prefix` (all of them for an empty prefix). A missing prefix gives an empty list.
    pub fn list_files(&self, repo: &str, prefix: &str) -> Result<Vec<RemoteFile>, HubError> {
        split_repo(repo)?;
        let mut url = self.url(
            &["api", "datasets", repo, "tree", "main", prefix],
            Some("recursive=true"),
        );
        let mut files = Vec::new();
        loop {
            let r = self.http.send(Req::new(Method::GET, url).key(KEY))?;
            if r.status() == 404 {
                return Ok(files);
            }
            let next = r.header("link").and_then(|l| next_link(&l));
            let entries: Vec<TreeEntry> = r.ok()?.json()?;
            files.extend(
                entries
                    .into_iter()
                    .filter(|e| e.kind == "file")
                    .map(|e| RemoteFile {
                        size: e.lfs.as_ref().map_or(e.size, |l| l.size),
                        sha256: e.lfs.map(|l| l.oid),
                        path: e.path,
                    }),
            );
            match next {
                Some(n) => {
                    url = Url::parse(&n)
                        .map_err(|e| HubError::Protocol(format!("bad Link URL: {e}")))?
                }
                None => return Ok(files),
            }
        }
    }

    /// Downloads one file to `dest` (making its folder), then checks its size and, when known, its sha256.
    pub fn download(&self, repo: &str, file: &RemoteFile, dest: &Path) -> Result<u64, HubError> {
        split_repo(repo)?;
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
        }
        let url = self.url(&["datasets", repo, "resolve", "main", &file.path], None);
        let n = self
            .http
            .send(Req::new(Method::GET, url).key(KEY))?
            .ok()?
            .save_to(dest)?;
        let problem = if n != file.size {
            Some(format!(
                "{}: got {n} bytes, expected {}",
                file.path, file.size
            ))
        } else if let Some(want) = &file.sha256 {
            let got = sha256_file(dest)?;
            (got != *want).then(|| format!("{}: sha256 {got} does not match {want}", file.path))
        } else {
            None
        };
        if let Some(p) = problem {
            let _ = std::fs::remove_file(dest);
            return Err(HubError::Protocol(p));
        }
        Ok(n)
    }

    /// Uploads `items` in one commit on `main`.
    pub fn upload(
        &self,
        repo: &str,
        items: &[UploadItem],
        message: &str,
    ) -> Result<UploadReport, HubError> {
        split_repo(repo)?;
        let planned = self.preupload(repo, items)?;
        let mut report = UploadReport::default();
        for chunk in planned.chunks(LFS_BATCH) {
            let lfs: Vec<&Planned> = chunk.iter().filter(|p| p.lfs_oid.is_some()).collect();
            if lfs.is_empty() {
                continue;
            }
            report.lfs += lfs.len();
            report.lfs_skipped += self.lfs_upload(repo, &lfs)?;
        }
        report.files = planned.len();
        self.commit(repo, &planned, message)?;
        Ok(report)
    }

    /// Asks the Hub which files go to LFS, and computes the sha256 of those.
    fn preupload<'a>(
        &self,
        repo: &str,
        items: &'a [UploadItem],
    ) -> Result<Vec<Planned<'a>>, HubError> {
        let mut planned = Vec::new();
        for chunk in items.chunks(PREUPLOAD_BATCH) {
            let mut files = Vec::new();
            for it in chunk {
                let size = std::fs::metadata(&it.local)
                    .map_err(|e| io_err(&it.local, e))?
                    .len();
                let mut sample = vec![0u8; 512];
                let n = File::open(&it.local)
                    .and_then(|mut f| f.read(&mut sample))
                    .map_err(|e| io_err(&it.local, e))?;
                sample.truncate(n);
                files.push(
                    json!({"path": it.path_in_repo, "size": size, "sample": B64.encode(&sample)}),
                );
            }
            let url = self.url(&["api", "datasets", repo, "preupload", "main"], None);
            let reply: PreuploadReply = self
                .http
                .send(
                    Req::new(Method::POST, url)
                        .key(KEY)
                        .json(&json!({"files": files})),
                )?
                .ok()?
                .json()?;
            let modes: HashMap<&str, &PreuploadFile> =
                reply.files.iter().map(|f| (f.path.as_str(), f)).collect();
            for it in chunk {
                let f = modes.get(it.path_in_repo.as_str()).ok_or_else(|| {
                    HubError::Protocol(format!("preupload did not answer for {}", it.path_in_repo))
                })?;
                if f.should_ignore {
                    continue;
                }
                let size = std::fs::metadata(&it.local)
                    .map_err(|e| io_err(&it.local, e))?
                    .len();
                let lfs_oid = match f.upload_mode.as_str() {
                    "lfs" => Some(sha256_file(&it.local)?),
                    "regular" => None,
                    other => {
                        return Err(HubError::Protocol(format!("unknown upload mode {other:?}")));
                    }
                };
                planned.push(Planned {
                    item: it,
                    size,
                    lfs_oid,
                });
            }
        }
        Ok(planned)
    }

    /// Uploads LFS objects the Hub does not have yet. Returns how many it already had.
    fn lfs_upload(&self, repo: &str, files: &[&Planned]) -> Result<usize, HubError> {
        let objects: Vec<Value> = files
            .iter()
            .map(|p| json!({"oid": p.lfs_oid, "size": p.size}))
            .collect();
        let body = json!({"operation": "upload", "transfers": ["basic", "multipart"], "objects": objects,
            "hash_algo": "sha256", "ref": {"name": "main"}});
        let (owner, name) = split_repo(repo)?;
        let url = self.url(
            &[
                "datasets",
                owner,
                &format!("{name}.git"),
                "info",
                "lfs",
                "objects",
                "batch",
            ],
            None,
        );
        let reply: BatchReply = self
            .http
            .send(
                Req::new(Method::POST, url)
                    .key(KEY)
                    .header("accept", LFS_TYPE)
                    .bytes(LFS_TYPE, serde_json::to_vec(&body).expect("json")),
            )?
            .ok()?
            .json()?;
        let mut skipped = 0;
        for obj in reply.objects {
            if let Some(err) = obj.error {
                return Err(HubError::Protocol(format!("LFS object {}: {err}", obj.oid)));
            }
            let p = files
                .iter()
                .find(|p| p.lfs_oid.as_deref() == Some(obj.oid.as_str()))
                .ok_or_else(|| {
                    HubError::Protocol(format!("LFS answered for unknown object {}", obj.oid))
                })?;
            let Some(actions) = obj.actions else {
                skipped += 1;
                continue;
            };
            if let Some(up) = &actions.upload {
                if up.header.contains_key("chunk_size") {
                    self.lfs_multipart(p, up)?;
                } else {
                    self.lfs_basic(p, up)?;
                }
            }
            if let Some(v) = &actions.verify {
                let mut req = Req::new(Method::POST, parse_href(&v.href)?).key(KEY);
                for (k, val) in &v.header {
                    req = req.header(k, val);
                }
                self.http
                    .send(req.json(&json!({"oid": obj.oid, "size": p.size})))?
                    .ok()?;
            }
        }
        Ok(skipped)
    }

    /// One PUT of the whole file to a pre-signed URL; no key goes with it.
    fn lfs_basic(&self, p: &Planned, up: &LfsAction) -> Result<(), HubError> {
        let mut req =
            Req::new(Method::PUT, parse_href(&up.href)?).file_part(&p.item.local, 0, p.size);
        for (k, v) in &up.header {
            req = req.header(k, v);
        }
        self.http.send(req)?.ok()?;
        Ok(())
    }

    /// PUT each `chunk_size` slice to its pre-signed URL (`"00001"`, `"00002"`, ...), then POST the ETags to `href`.
    fn lfs_multipart(&self, p: &Planned, up: &LfsAction) -> Result<(), HubError> {
        let chunk: u64 = up.header["chunk_size"]
            .parse()
            .map_err(|_| HubError::Protocol("bad chunk_size".into()))?;
        if chunk == 0 {
            return Err(HubError::Protocol("chunk_size is 0".into()));
        }
        let mut parts: Vec<(u64, &String)> = up
            .header
            .iter()
            .filter_map(|(k, v)| {
                k.parse::<u64>()
                    .ok()
                    .filter(|_| k.chars().all(|c| c.is_ascii_digit()))
                    .map(|n| (n, v))
            })
            .collect();
        parts.sort();
        let mut etags = Vec::new();
        for (n, href) in parts {
            let offset = (n - 1) * chunk;
            let len = chunk.min(p.size.saturating_sub(offset));
            let r = self
                .http
                .send(Req::new(Method::PUT, parse_href(href)?).file_part(
                    &p.item.local,
                    offset,
                    len,
                ))?
                .ok()?;
            let etag = r
                .header("etag")
                .ok_or_else(|| HubError::Protocol(format!("part {n} has no ETag")))?;
            etags.push(json!({"partNumber": n, "etag": etag}));
        }
        let body = json!({"oid": p.lfs_oid, "parts": etags});
        self.http
            .send(
                Req::new(Method::POST, parse_href(&up.href)?)
                    .header("accept", LFS_TYPE)
                    .bytes(LFS_TYPE, serde_json::to_vec(&body).expect("json")),
            )?
            .ok()?;
        Ok(())
    }

    fn commit(&self, repo: &str, planned: &[Planned], message: &str) -> Result<(), HubError> {
        let mut lines =
            vec![json!({"key": "header", "value": {"summary": message, "description": ""}})];
        for p in planned {
            let path = &p.item.path_in_repo;
            lines.push(match &p.lfs_oid {
                Some(oid) => json!({"key": "lfsFile", "value": {"path": path, "algo": "sha256", "oid": oid, "size": p.size}}),
                None => {
                    let content = std::fs::read(&p.item.local).map_err(|e| io_err(&p.item.local, e))?;
                    json!({"key": "file", "value": {"content": B64.encode(&content), "path": path, "encoding": "base64"}})
                }
            });
        }
        let mut body = Vec::new();
        for l in lines {
            body.extend(serde_json::to_vec(&l).expect("json"));
            body.push(b'\n');
        }
        let url = self.url(&["api", "datasets", repo, "commit", "main"], None);
        self.http
            .send(
                Req::new(Method::POST, url)
                    .key(KEY)
                    .bytes("application/x-ndjson", body),
            )?
            .ok()?;
        Ok(())
    }
}

fn parse_href(href: &str) -> Result<Url, HubError> {
    Url::parse(href).map_err(|e| HubError::Protocol(format!("bad upload URL: {e}")))
}

/// The URL of `rel="next"` in a `Link` header.
fn next_link(link: &str) -> Option<String> {
    link.split(',').find_map(|part| {
        let (url, params) = part.split_once(';')?;
        params
            .split(';')
            .any(|p| p.trim().replace(' ', "") == "rel=\"next\"")
            .then(|| {
                url.trim()
                    .trim_start_matches('<')
                    .trim_end_matches('>')
                    .to_string()
            })
    })
}
