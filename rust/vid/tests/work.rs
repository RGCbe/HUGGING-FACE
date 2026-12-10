use reqwest::Url;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;
use testserver::{Canned, Recorded, TestServer};
use vid::work::{Selection, WorkError, check_owner, normalize_prefix, pull, push, safe_relative};
use vidcore::http::{Http, HttpOptions};
use vidcore::hub::{Hub, sha256_file};
use vidcore::secrets::{KeyRules, Secret, default_rules};

const HF: &str = "hf_test_value_123456";

/// Key rules with HF_TOKEN allowed on the test server, on the real Hugging Face paths.
fn keys_for(s: &TestServer) -> KeyRules {
    let mut rule = default_rules()
        .into_iter()
        .find(|r| r.env == "HF_TOKEN")
        .unwrap();
    rule.scheme = "http".into();
    rule.host = "127.0.0.1".into();
    rule.port = Some(s.port());
    KeyRules::from_pairs(vec![(rule, Secret::new(HF.into()))])
}

fn hub_for(s: &TestServer) -> Hub {
    let opts = HttpOptions {
        retries: 0,
        backoff: Duration::from_millis(10),
        timeout: Duration::from_secs(20),
    };
    Hub::new(
        Http::with_options(keys_for(s), opts).unwrap(),
        Url::parse(&s.base()).unwrap(),
    )
}

fn sel(include: &[&str], exclude: &[&str]) -> Selection {
    Selection {
        include: include.iter().map(|s| s.to_string()).collect(),
        exclude: exclude.iter().map(|s| s.to_string()).collect(),
    }
}

fn commit_paths(reqs: &[Recorded]) -> Vec<String> {
    let commit = reqs
        .iter()
        .find(|r| r.path.starts_with("/api/datasets/Rggroups/x/commit/main"))
        .expect("a commit request");
    String::from_utf8(commit.body.clone())
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["value"]["path"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect()
}

fn private_ok() -> Canned {
    Canned::new("GET", "/api/datasets/Rggroups/x", 200).body(r#"{"private":true}"#)
}

fn preupload_regular(paths: &[&str]) -> Canned {
    let files: Vec<Value> = paths
        .iter()
        .map(|p| serde_json::json!({"path": p, "uploadMode": "regular", "shouldIgnore": false}))
        .collect();
    Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200)
        .body(serde_json::json!({"files": files}).to_string())
}

fn is_empty_dir(p: &Path) -> bool {
    std::fs::read_dir(p).unwrap().next().is_none()
}

#[test]
fn prefix_forms_are_the_same() {
    for p in ["SLUG", "SLUG/", "/SLUG/"] {
        assert_eq!(normalize_prefix(p).unwrap(), "SLUG/");
    }
    assert_eq!(normalize_prefix("").unwrap(), "");
    assert_eq!(normalize_prefix("money/SLUG").unwrap(), "money/SLUG/");
    for bad in ["a/../b", "a\\b", "a//b"] {
        assert!(normalize_prefix(bad).is_err(), "{bad}");
    }
}

#[test]
fn unsafe_remote_paths_refused() {
    for p in [
        "SLUG/../x",
        "SLUG//x",
        "SLUG/a\\b",
        "SLUG/./x",
        "SLUG/",
        "OTHER/x",
    ] {
        assert!(safe_relative(p, "SLUG/").is_err(), "{p}");
    }
    assert_eq!(
        safe_relative("SLUG/a/b.txt", "SLUG/").unwrap(),
        PathBuf::from("a/b.txt")
    );
    assert_eq!(
        safe_relative("a/b.txt", "").unwrap(),
        PathBuf::from("a/b.txt")
    );
}

#[test]
fn owner_only() {
    assert!(check_owner("Rggroups/manoj-explains-work").is_ok());
    for r in [
        "someone/x",
        "Rggroups",
        "Rggroups/a/b",
        "rggroups-evil/x",
        "Rggroups/",
        "Rggroups/a b",
    ] {
        assert!(check_owner(r).is_err(), "{r}");
    }
    assert_eq!(
        check_owner("someone/x").unwrap_err().to_string(),
        "only the owner's datasets (Rggroups/...) are allowed"
    );
}

#[test]
fn push_skips_symlink_and_secret_names() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "hello").unwrap();
    std::fs::write(d.path().join("env.sh"), "export X=1").unwrap();
    std::fs::create_dir(d.path().join("sub")).unwrap();
    std::fs::write(d.path().join("sub/.env"), "X=1").unwrap();
    std::os::unix::fs::symlink("/etc/hostname", d.path().join("link")).unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            private_ok(),
            preupload_regular(&["SLUG/a.txt"]),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    let report = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&[], &[]),
        "m",
    )
    .unwrap();
    for want in [
        "env.sh (secret-like name)",
        "sub/.env (secret-like name)",
        "link (symlink)",
    ] {
        assert!(
            report.skipped.iter().any(|s| s == want),
            "{want} not in {:?}",
            report.skipped
        );
    }
    assert_eq!(commit_paths(&s.requests()), vec!["SLUG/a.txt"]);
    assert_eq!(report.uploaded.files, 1);
}

#[test]
fn push_skips_secret_names_at_any_depth() {
    let d = tempfile::tempdir().unwrap();
    let files = [
        "ok.txt",
        "prod.env",
        "sub/yt.env",
        "sub/client_secret_1.json",
        "sub/.envrc",
        "sub/.netrc",
        "keys/id_ed25519",
        "keys/cert.p12",
        "sub/.git/config",
        "sub/.cache/huggingface/token",
        "sub/ok2.txt",
    ];
    for f in files {
        let p = d.path().join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
    }
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            private_ok(),
            preupload_regular(&["SLUG/ok.txt", "SLUG/sub/ok2.txt"]),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    let report = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&[], &[]),
        "m",
    )
    .unwrap();
    for f in &files[1..10] {
        let want = format!("{f} (secret-like name)");
        assert!(
            report.skipped.contains(&want),
            "{want} not in {:?}",
            report.skipped
        );
    }
    let mut paths = commit_paths(&s.requests());
    paths.sort();
    assert_eq!(paths, vec!["SLUG/ok.txt", "SLUG/sub/ok2.txt"]);
}

#[test]
fn push_refuses_file_with_key_value_before_any_request() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "fine").unwrap();
    std::fs::write(d.path().join("notes.txt"), format!("token = {HF}\n")).unwrap();
    let s = TestServer::start("127.0.0.1", vec![private_ok()]);
    let e = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&[], &[]),
        "m",
    )
    .unwrap_err();
    match e {
        WorkError::SecretInFile { file, env } => {
            assert_eq!((file.as_str(), env.as_str()), ("notes.txt", "HF_TOKEN"))
        }
        other => panic!("{other}"),
    }
    assert!(s.requests().is_empty());
}

#[test]
fn push_refuses_file_with_unruled_key_value_before_any_request() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "fine").unwrap();
    std::fs::write(
        d.path().join("r2.sh"),
        "export CF_2_Secret_Access_Key=r2-secret-value-0123456789\n",
    )
    .unwrap();
    let s = TestServer::start("127.0.0.1", vec![private_ok()]);
    let keys = keys_for(&s).with_scan_vars(vec![(
        "CF_2_Secret_Access_Key".to_string(),
        "r2-secret-value-0123456789".to_string(),
    )]);
    let e = push(
        &hub_for(&s),
        &keys,
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&[], &[]),
        "m",
    )
    .unwrap_err();
    match e {
        WorkError::SecretInFile { file, env } => assert_eq!(
            (file.as_str(), env.as_str()),
            ("r2.sh", "CF_2_Secret_Access_Key")
        ),
        other => panic!("{other}"),
    }
    assert!(s.requests().is_empty());
}

#[test]
fn push_finds_key_across_block_boundary() {
    let d = tempfile::tempdir().unwrap();
    let mut big = vec![b'x'; (1 << 20) - 5];
    big.extend_from_slice(HF.as_bytes());
    std::fs::write(d.path().join("big.bin"), &big).unwrap();
    let s = TestServer::start("127.0.0.1", vec![]);
    let e = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "",
        &sel(&[], &[]),
        "m",
    )
    .unwrap_err();
    assert!(matches!(e, WorkError::SecretInFile { .. }), "{e}");
}

#[test]
fn push_refuses_public_dataset() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "hello").unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/api/datasets/Rggroups/x", 200).body(r#"{"private":false}"#)],
    );
    let e = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&[], &[]),
        "m",
    )
    .unwrap_err();
    assert_eq!(e.to_string(), "Rggroups/x is not private: not uploading");
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn push_creates_missing_dataset_private() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "hello").unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/api/datasets/Rggroups/x", 404),
            Canned::new("POST", "/api/repos/create", 200),
            private_ok(),
            preupload_regular(&["SLUG/a.txt"]),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG/",
        &sel(&[], &[]),
        "m",
    )
    .unwrap();
    let reqs = s.requests();
    let create: Value = serde_json::from_slice(&reqs[1].body).unwrap();
    assert_eq!(create["private"], true);
    assert_eq!(commit_paths(&reqs), vec!["SLUG/a.txt"]);
}

#[test]
fn push_empty_selection_makes_no_commit() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.txt"), "hello").unwrap();
    let s = TestServer::start("127.0.0.1", vec![]);
    let report = push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&["*.json"], &[]),
        "m",
    )
    .unwrap();
    assert_eq!(report.uploaded.files, 0);
    assert!(s.requests().is_empty());
}

#[test]
fn push_include_and_exclude_filter() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("out/clips/a")).unwrap();
    std::fs::write(d.path().join("out/clips/a/b.mp4"), "v").unwrap();
    std::fs::write(d.path().join("out/clips/skip.tmp"), "t").unwrap();
    std::fs::write(d.path().join("other.txt"), "o").unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            private_ok(),
            preupload_regular(&["out/clips/a/b.mp4"]),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    push(
        &hub_for(&s),
        &keys_for(&s),
        "Rggroups/x",
        d.path(),
        "",
        &sel(&["out/clips/*"], &["*.tmp"]),
        "m",
    )
    .unwrap();
    assert_eq!(commit_paths(&s.requests()), vec!["out/clips/a/b.mp4"]);
}

#[test]
fn pull_refuses_escaping_path_and_writes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/api/datasets/Rggroups/x/tree/main/SLUG", 200).body(
                r#"[{"type":"file","path":"SLUG/ok.txt","size":2},{"type":"file","path":"SLUG/../../evil","size":4}]"#,
            ),
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/SLUG/ok.txt", 200).body("ok"),
        ],
    );
    let e = pull(&hub_for(&s), "Rggroups/x", d.path(), "SLUG", &sel(&[], &[])).unwrap_err();
    assert!(matches!(e, WorkError::UnsafePath(_)), "{e}");
    assert!(is_empty_dir(d.path()));
}

#[test]
fn pull_include_matches_like_fnmatch() {
    let d = tempfile::tempdir().unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/api/datasets/Rggroups/x/tree/main/SLUG", 200).body(
                r#"[{"type":"file","path":"SLUG/out/clips/a/b.mp4","size":1},{"type":"file","path":"SLUG/voice/v.wav","size":1}]"#,
            ),
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/SLUG/out/clips/a/b.mp4", 200).body("v"),
        ],
    );
    let r = pull(
        &hub_for(&s),
        "Rggroups/x",
        d.path(),
        "SLUG",
        &sel(&["out/clips/*"], &[]),
    )
    .unwrap();
    assert_eq!((r.listed, r.downloaded, r.up_to_date), (2, 1, 0));
    assert_eq!(
        std::fs::read(d.path().join("out/clips/a/b.mp4")).unwrap(),
        b"v"
    );
    assert!(!d.path().join("voice").exists());
}

#[test]
fn pull_skips_up_to_date_lfs_file() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("big.bin"), "hello").unwrap();
    let sha = sha256_file(&d.path().join("big.bin")).unwrap();
    let listing = format!(
        r#"[{{"type":"file","path":"SLUG/big.bin","size":5,"lfs":{{"oid":"{sha}","size":5}}}}]"#
    );
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/api/datasets/Rggroups/x/tree/main/SLUG", 200).body(listing)],
    );
    let r = pull(&hub_for(&s), "Rggroups/x", d.path(), "SLUG", &sel(&[], &[])).unwrap();
    assert_eq!((r.downloaded, r.up_to_date), (0, 1));
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn pull_redownloads_regular_file_even_with_same_size() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.json"), "old").unwrap();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/api/datasets/Rggroups/x/tree/main/SLUG", 200)
                .body(r#"[{"type":"file","path":"SLUG/a.json","size":3}]"#),
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/SLUG/a.json", 200).body("new"),
        ],
    );
    let r = pull(&hub_for(&s), "Rggroups/x", d.path(), "SLUG", &sel(&[], &[])).unwrap();
    assert_eq!(r.downloaded, 1);
    assert_eq!(std::fs::read(d.path().join("a.json")).unwrap(), b"new");
}
