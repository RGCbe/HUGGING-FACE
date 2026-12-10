//! `vid work ls|pull|push`: keep a run's work folder in the owner's private Hugging Face dataset.
//!
//! Replaces `videos/manga/work_backup.py` and the dataset code in the skills, with the same layout (`SLUG/` prefixes,
//! fnmatch-style patterns). A push never follows a symlink, never uploads a secret-like file name, and stops before
//! any request if a file holds the value of a loaded key. A pull never writes outside its folder.

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use vidcore::hub::{Hub, HubError, RemoteFile, UploadItem, UploadReport, sha256_file};
use vidcore::secrets::KeyRules;

/// File names never uploaded, whatever `--include` says, matched against the file's own name at any depth (as
/// `.gitignore` matches a pattern without `/`). Covers the key rules of the repository's `.gitignore` and common
/// key and login files.
pub const ALWAYS_EXCLUDE: &[&str] = &[
    "*env.sh",
    ".env",
    ".env.*",
    "*.env",
    ".envrc",
    ".netrc",
    ".git-credentials",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "id_rsa*",
    "id_ecdsa*",
    "id_ed25519*",
    "*token*.json",
    "*credentials*.json",
    "client_secret*.json",
];

/// Folders never uploaded, at any depth (git data and tool caches, which can hold logins).
pub const ALWAYS_EXCLUDE_DIRS: &[&str] = &[".git", ".cache"];

/// Whether `rel` (a `/`-separated path) is inside an [`ALWAYS_EXCLUDE_DIRS`] folder or has a file name in `names`.
fn secret_like(rel: &str, names: &GlobSet) -> bool {
    let mut parts = rel.split('/');
    let name = parts.next_back().unwrap_or(rel);
    parts.any(|p| ALWAYS_EXCLUDE_DIRS.contains(&p)) || names.is_match(name)
}

const OWNER: &str = "Rggroups";
const BLOCK: usize = 1 << 20;
const OVERLAP: usize = 1024;

#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullReport {
    /// Files under the prefix before `--include` was applied.
    pub listed: usize,
    pub downloaded: usize,
    pub up_to_date: usize,
}

#[derive(Debug, Clone)]
pub struct PushReport {
    pub uploaded: UploadReport,
    pub skipped: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkError {
    #[error("only the owner's datasets (Rggroups/...) are allowed")]
    NotOwner(String),
    #[error("unsafe path: {0}")]
    UnsafePath(String),
    #[error("{file} holds the value of {env}: not uploading")]
    SecretInFile { file: String, env: String },
    #[error("{0}")]
    Hub(#[from] HubError),
    #[error("file error: {0}")]
    Io(String),
    #[error("bad pattern: {0}")]
    Glob(String),
}

/// `"SLUG"`, `"SLUG/"` and `"/SLUG/"` all give `"SLUG/"`; `""` stays `""`.
pub fn normalize_prefix(p: &str) -> Result<String, WorkError> {
    let t = p.trim_matches('/');
    if t.is_empty() {
        return Ok(String::new());
    }
    if t.contains('\\') || t.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return Err(WorkError::UnsafePath(p.to_string()));
    }
    Ok(format!("{t}/"))
}

/// The part of a dataset path under `prefix`, refused if it could leave the folder.
pub fn safe_relative(remote: &str, prefix: &str) -> Result<PathBuf, WorkError> {
    let bad = || WorkError::UnsafePath(remote.to_string());
    let rel = remote.strip_prefix(prefix).ok_or_else(bad)?;
    if rel.is_empty()
        || rel.starts_with('/')
        || rel.contains('\\')
        || rel
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err(bad());
    }
    let path = PathBuf::from(rel);
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(bad());
    }
    Ok(path)
}

/// Only `Rggroups/<name>`, with a name of letters, digits, `.`, `_` and `-`.
pub fn check_owner(repo: &str) -> Result<(), WorkError> {
    let ok = repo.split_once('/').is_some_and(|(owner, name)| {
        owner == OWNER
            && !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    });
    if ok {
        Ok(())
    } else {
        Err(WorkError::NotOwner(repo.to_string()))
    }
}

/// fnmatch-style: `*` also matches `/`, as Python's `allow_patterns` did.
fn globset(patterns: &[impl AsRef<str>]) -> Result<GlobSet, WorkError> {
    let mut b = GlobSetBuilder::new();
    for p in patterns {
        let g = GlobBuilder::new(p.as_ref())
            .literal_separator(false)
            .build()
            .map_err(|e| WorkError::Glob(e.to_string()))?;
        b.add(g);
    }
    b.build().map_err(|e| WorkError::Glob(e.to_string()))
}

pub fn ls(hub: &Hub, repo: &str, prefix: &str) -> Result<Vec<RemoteFile>, WorkError> {
    check_owner(repo)?;
    Ok(hub.list_files(repo, &normalize_prefix(prefix)?)?)
}

pub fn pull(
    hub: &Hub,
    repo: &str,
    dir: &Path,
    prefix: &str,
    sel: &Selection,
) -> Result<PullReport, WorkError> {
    check_owner(repo)?;
    let prefix = normalize_prefix(prefix)?;
    let include = (!sel.include.is_empty())
        .then(|| globset(&sel.include))
        .transpose()?;
    let files = hub.list_files(repo, &prefix)?;
    // Check every path before writing anything.
    let mut todo = Vec::new();
    for f in &files {
        let rel = safe_relative(&f.path, &prefix)?;
        let rel_str = rel.to_string_lossy();
        if include
            .as_ref()
            .is_none_or(|g| g.is_match(rel_str.as_ref()))
        {
            todo.push((f, dir.join(&rel)));
        }
    }
    let mut report = PullReport {
        listed: files.len(),
        downloaded: 0,
        up_to_date: 0,
    };
    for (f, dest) in todo {
        if up_to_date(f, &dest)? {
            report.up_to_date += 1;
        } else {
            hub.download(repo, f, &dest)?;
            report.downloaded += 1;
        }
    }
    Ok(report)
}

/// An LFS file with the same size and sha256 is up to date; a regular file is always fetched again (it is small,
/// and the same size does not mean the same content).
fn up_to_date(f: &RemoteFile, dest: &Path) -> Result<bool, WorkError> {
    let Some(want) = &f.sha256 else {
        return Ok(false);
    };
    match std::fs::metadata(dest) {
        Ok(m) if m.is_file() && m.len() == f.size => Ok(sha256_file(dest)? == *want),
        _ => Ok(false),
    }
}

pub fn push(
    hub: &Hub,
    keys: &KeyRules,
    repo: &str,
    dir: &Path,
    prefix: &str,
    sel: &Selection,
    message: &str,
) -> Result<PushReport, WorkError> {
    check_owner(repo)?;
    let prefix = normalize_prefix(prefix)?;
    let always = globset(ALWAYS_EXCLUDE)?;
    let exclude = globset(&sel.exclude)?;
    let include = (!sel.include.is_empty())
        .then(|| globset(&sel.include))
        .transpose()?;

    let mut found = Vec::new();
    let mut skipped = Vec::new();
    walk(dir, dir, &mut found, &mut skipped)?;
    let mut items = Vec::new();
    for (rel, local) in found {
        if secret_like(&rel, &always) {
            skipped.push(format!("{rel} (secret-like name)"));
        } else if exclude.is_match(&rel) || include.as_ref().is_some_and(|g| !g.is_match(&rel)) {
            continue;
        } else {
            items.push(UploadItem {
                local,
                path_in_repo: format!("{prefix}{rel}"),
            });
        }
    }
    for it in &items {
        if let Some(env) = holds_key(keys, &it.local)? {
            return Err(WorkError::SecretInFile {
                file: it.path_in_repo[prefix.len()..].to_string(),
                env,
            });
        }
    }
    if items.is_empty() {
        return Ok(PushReport {
            uploaded: UploadReport::default(),
            skipped,
        });
    }
    match hub.dataset_private(repo)? {
        Some(true) => {}
        Some(false) => return Err(HubError::NotPrivate(repo.to_string()).into()),
        None => {
            hub.create_private_dataset(repo)?;
            if hub.dataset_private(repo)? != Some(true) {
                return Err(HubError::NotPrivate(repo.to_string()).into());
            }
        }
    }
    let uploaded = hub.upload(repo, &items, message)?;
    Ok(PushReport { uploaded, skipped })
}

/// Regular files under `dir`, sorted, as (`/`-separated relative path, full path). Symlinks are reported, not followed.
fn walk(
    root: &Path,
    dir: &Path,
    found: &mut Vec<(String, PathBuf)>,
    skipped: &mut Vec<String>,
) -> Result<(), WorkError> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| WorkError::Io(format!("{}: {e}", dir.display())))?
        .collect::<Result<_, _>>()
        .map_err(|e| WorkError::Io(format!("{}: {e}", dir.display())))?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let rel = path
            .strip_prefix(root)
            .ok()
            .and_then(|r| r.to_str())
            .ok_or_else(|| WorkError::UnsafePath(path.to_string_lossy().into_owned()))?
            .to_string();
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|e| WorkError::Io(format!("{}: {e}", path.display())))?;
        if meta.file_type().is_symlink() {
            skipped.push(format!("{rel} (symlink)"));
        } else if meta.is_dir() {
            walk(root, &path, found, skipped)?;
        } else if meta.is_file() {
            found.push((rel, path));
        } else {
            skipped.push(format!("{rel} (not a regular file)"));
        }
    }
    Ok(())
}

/// The env name of a loaded key whose value is in the file, read in 1 MiB blocks with a 1 KiB overlap.
fn holds_key(keys: &KeyRules, path: &Path) -> Result<Option<String>, WorkError> {
    let io = |e: std::io::Error| WorkError::Io(format!("{}: {e}", path.display()));
    let mut f = File::open(path).map_err(io)?;
    let mut window: Vec<u8> = Vec::with_capacity(BLOCK + OVERLAP);
    let mut buf = vec![0u8; BLOCK];
    loop {
        let n = f.read(&mut buf).map_err(io)?;
        if n == 0 {
            return Ok(None);
        }
        window.extend_from_slice(&buf[..n]);
        if let Some(env) = keys.found_in(&window) {
            return Ok(Some(env));
        }
        let keep = window.len().min(OVERLAP);
        window.drain(..window.len() - keep);
    }
}
