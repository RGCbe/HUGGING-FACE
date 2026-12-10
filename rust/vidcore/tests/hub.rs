use reqwest::Url;
use serde_json::{Value, json};
use std::time::Duration;
use testserver::{Canned, Recorded, TestServer};
use vidcore::http::{Http, HttpError, HttpOptions};
use vidcore::hub::{Hub, HubError, RemoteFile, UploadItem, sha256_file};
use vidcore::secrets::{KeyError, KeyRules, Secret, default_rules};

const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// A Hub on the test server, with HF_TOKEN allowed on the same paths as the real Hugging Face rule.
fn hub_for(s: &TestServer) -> Hub {
    let mut rule = default_rules()
        .into_iter()
        .find(|r| r.env == "HF_TOKEN")
        .unwrap();
    rule.scheme = "http".into();
    rule.host = "127.0.0.1".into();
    rule.port = Some(s.port());
    let keys = KeyRules::from_pairs(vec![(rule, Secret::new("hf_test_value_123456".into()))]);
    let opts = HttpOptions {
        retries: 1,
        backoff: Duration::from_millis(10),
        timeout: Duration::from_secs(20),
    };
    Hub::new(
        Http::with_options(keys, opts).unwrap(),
        Url::parse(&s.base()).unwrap(),
    )
}

fn ndjson(r: &Recorded) -> Vec<Value> {
    String::from_utf8(r.body.clone())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn find<'a>(reqs: &'a [Recorded], method: &str, path: &str) -> Vec<&'a Recorded> {
    reqs.iter()
        .filter(|r| r.method == method && r.path.starts_with(path))
        .collect()
}

#[test]
fn sha256_file_of_hello() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("h");
    std::fs::write(&f, "hello").unwrap();
    assert_eq!(sha256_file(&f).unwrap(), HELLO_SHA);
}

#[test]
fn private_none_on_404() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/api/datasets/Rggroups/x", 404)],
    );
    assert_eq!(hub_for(&s).dataset_private("Rggroups/x").unwrap(), None);
    assert!(s.requests()[0].header("authorization").is_some());
}

#[test]
fn private_true_is_read() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/api/datasets/Rggroups/x", 200)
                .body(r#"{"id":"Rggroups/x","private":true}"#),
        ],
    );
    assert_eq!(
        hub_for(&s).dataset_private("Rggroups/x").unwrap(),
        Some(true)
    );
}

#[test]
fn create_treats_409_as_ok() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("POST", "/api/repos/create", 409)],
    );
    hub_for(&s).create_private_dataset("Rggroups/x").unwrap();
    let body: Value = serde_json::from_slice(&s.requests()[0].body).unwrap();
    assert_eq!(
        body,
        json!({"type": "dataset", "name": "x", "organization": "Rggroups", "private": true})
    );
}

#[test]
fn list_follows_link_pages_and_keeps_files() {
    let base = "/api/datasets/Rggroups/x/tree/main/s?recursive=true";
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", base, 200)
                .header("Link", &format!("<{{base}}{base}&cursor=2>; rel=\"next\""))
                .body(r#"[{"type":"directory","path":"s/a"},{"type":"file","path":"s/a/1.txt","size":3}]"#),
            Canned::new("GET", &format!("{base}&cursor=2"), 200)
                .body(r#"[{"type":"file","path":"s/b.mp4","size":10,"lfs":{"oid":"ab12","size":10}}]"#),
        ],
    );
    let files = hub_for(&s).list_files("Rggroups/x", "s/").unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(
        (
            files[0].path.as_str(),
            files[0].size,
            files[0].sha256.clone()
        ),
        ("s/a/1.txt", 3, None)
    );
    assert_eq!(files[1].path, "s/b.mp4");
    assert_eq!(files[1].size, 10);
    assert_eq!(files[1].sha256.as_deref(), Some("ab12"));
    assert_eq!(s.requests().len(), 2);
}

#[test]
fn list_missing_prefix_is_empty() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new(
            "GET",
            "/api/datasets/Rggroups/x/tree/main/nope",
            404,
        )],
    );
    assert!(
        hub_for(&s)
            .list_files("Rggroups/x", "nope/")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn download_checks_sha256() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/s/a.txt", 200).body("hello"),
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/s/a.txt", 200).body("hello"),
        ],
    );
    let hub = hub_for(&s);
    let d = tempfile::tempdir().unwrap();
    let good = RemoteFile {
        path: "s/a.txt".into(),
        size: 5,
        sha256: Some(HELLO_SHA.into()),
    };
    let dest = d.path().join("sub/a.txt");
    assert_eq!(hub.download("Rggroups/x", &good, &dest).unwrap(), 5);
    assert_eq!(std::fs::read(&dest).unwrap(), b"hello");
    let bad = RemoteFile {
        sha256: Some("00".repeat(32)),
        ..good
    };
    let dest2 = d.path().join("b.txt");
    assert!(matches!(
        hub.download("Rggroups/x", &bad, &dest2),
        Err(HubError::Protocol(_))
    ));
    assert!(!dest2.exists());
}

#[test]
fn download_checks_size() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/datasets/Rggroups/x/resolve/main/a", 200).body("hello")],
    );
    let d = tempfile::tempdir().unwrap();
    let f = RemoteFile {
        path: "a".into(),
        size: 6,
        sha256: None,
    };
    let dest = d.path().join("a");
    assert!(matches!(
        hub_for(&s).download("Rggroups/x", &f, &dest),
        Err(HubError::Protocol(_))
    ));
    assert!(!dest.exists());
}

#[test]
fn download_retries_when_body_is_cut_off() {
    let full: Vec<u8> = (0..100u8).collect();
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/f.bin", 200)
                .header("Content-Length", "100")
                .body(full[..10].to_vec()),
            Canned::new("GET", "/datasets/Rggroups/x/resolve/main/f.bin", 200).body(full.clone()),
        ],
    );
    let d = tempfile::tempdir().unwrap();
    let f = RemoteFile {
        path: "f.bin".into(),
        size: 100,
        sha256: None,
    };
    let dest = d.path().join("f.bin");
    assert_eq!(hub_for(&s).download("Rggroups/x", &f, &dest).unwrap(), 100);
    assert_eq!(std::fs::read(&dest).unwrap(), full);
    assert!(!d.path().join("f.bin.part").exists());
    assert_eq!(s.requests().len(), 2);
}

/// Two files: a.txt (regular) and big.bin (LFS), both under s/.
fn two_files(d: &std::path::Path) -> (Vec<UploadItem>, Vec<u8>) {
    std::fs::write(d.join("a.txt"), "hello").unwrap();
    let big: Vec<u8> = (0..10u8).collect();
    std::fs::write(d.join("big.bin"), &big).unwrap();
    let items = vec![
        UploadItem {
            local: d.join("a.txt"),
            path_in_repo: "s/a.txt".into(),
        },
        UploadItem {
            local: d.join("big.bin"),
            path_in_repo: "s/big.bin".into(),
        },
    ];
    (items, big)
}

const PREUPLOAD: &str = r#"{"files":[{"path":"s/a.txt","uploadMode":"regular","shouldIgnore":false},{"path":"s/big.bin","uploadMode":"lfs","shouldIgnore":false}]}"#;

#[test]
fn upload_regular_and_lfs_basic() {
    let d = tempfile::tempdir().unwrap();
    let (items, big) = two_files(d.path());
    let oid = sha256_file(&items[1].local).unwrap();
    let b = TestServer::start("localhost", vec![Canned::new("PUT", "/put/big", 200)]);
    let batch = json!({"transfer": "basic", "objects": [{"oid": oid, "size": 10,
        "actions": {"upload": {"href": format!("{}/put/big", b.base()), "header": {"x-amz-test": "1"}}}}]});
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200).body(PREUPLOAD),
            Canned::new(
                "POST",
                "/datasets/Rggroups/x.git/info/lfs/objects/batch",
                200,
            )
            .body(batch.to_string()),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200)
                .body(r#"{"commitOid":"c1"}"#),
        ],
    );
    let report = hub_for(&a)
        .upload("Rggroups/x", &items, "test push")
        .unwrap();
    assert_eq!((report.files, report.lfs, report.lfs_skipped), (2, 1, 0));

    let put = &b.requests()[0];
    assert_eq!(put.body, big);
    assert_eq!(put.header("authorization"), None);
    assert_eq!(put.header("x-amz-test"), Some("1"));

    let reqs = a.requests();
    let pre: Value = serde_json::from_slice(
        &find(&reqs, "POST", "/api/datasets/Rggroups/x/preupload/main")[0].body,
    )
    .unwrap();
    assert_eq!(pre["files"][0]["path"], "s/a.txt");
    assert_eq!(pre["files"][0]["size"], 5);
    assert_eq!(pre["files"][0]["sample"], "aGVsbG8=");
    let batch_req = find(
        &reqs,
        "POST",
        "/datasets/Rggroups/x.git/info/lfs/objects/batch",
    )[0];
    assert_eq!(
        batch_req.header("accept"),
        Some("application/vnd.git-lfs+json")
    );
    let batch_body: Value = serde_json::from_slice(&batch_req.body).unwrap();
    assert_eq!(batch_body["operation"], "upload");
    assert_eq!(batch_body["objects"][0]["oid"], oid);

    let commit = find(&reqs, "POST", "/api/datasets/Rggroups/x/commit/main")[0];
    assert_eq!(commit.header("content-type"), Some("application/x-ndjson"));
    assert!(commit.header("authorization").is_some());
    let lines = ndjson(commit);
    assert_eq!(
        lines[0],
        json!({"key": "header", "value": {"summary": "test push", "description": ""}})
    );
    assert_eq!(
        lines[1],
        json!({"key": "file", "value": {"content": "aGVsbG8=", "path": "s/a.txt", "encoding": "base64"}})
    );
    assert_eq!(
        lines[2],
        json!({"key": "lfsFile", "value": {"path": "s/big.bin", "algo": "sha256", "oid": oid, "size": 10}})
    );
}

#[test]
fn upload_multipart_collects_etags() {
    let d = tempfile::tempdir().unwrap();
    let (items, big) = two_files(d.path());
    let oid = sha256_file(&items[1].local).unwrap();
    let b = TestServer::start(
        "localhost",
        vec![
            Canned::new("PUT", "/p1", 200).header("ETag", "\"e1\""),
            Canned::new("PUT", "/p2", 200).header("ETag", "\"e2\""),
            Canned::new("PUT", "/p3", 200).header("ETag", "\"e3\""),
            Canned::new("POST", "/complete", 200),
        ],
    );
    let bb = b.base();
    let batch = json!({"transfer": "multipart", "objects": [{"oid": oid, "size": 10, "actions": {"upload": {
        "href": format!("{bb}/complete"),
        "header": {"chunk_size": "4", "00001": format!("{bb}/p1"), "00002": format!("{bb}/p2"), "00003": format!("{bb}/p3")}}}}]});
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200).body(PREUPLOAD),
            Canned::new(
                "POST",
                "/datasets/Rggroups/x.git/info/lfs/objects/batch",
                200,
            )
            .body(batch.to_string()),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    hub_for(&a).upload("Rggroups/x", &items, "m").unwrap();
    let reqs = b.requests();
    let puts: Vec<&Recorded> = reqs.iter().filter(|r| r.method == "PUT").collect();
    assert_eq!(
        puts.iter().map(|r| r.body.clone()).collect::<Vec<_>>(),
        vec![big[0..4].to_vec(), big[4..8].to_vec(), big[8..10].to_vec()]
    );
    assert!(reqs.iter().all(|r| r.header("authorization").is_none()));
    let done: Value = serde_json::from_slice(&find(&reqs, "POST", "/complete")[0].body).unwrap();
    assert_eq!(
        done,
        json!({"oid": oid, "parts": [
        {"partNumber": 1, "etag": "\"e1\""}, {"partNumber": 2, "etag": "\"e2\""}, {"partNumber": 3, "etag": "\"e3\""}]})
    );
}

#[test]
fn upload_skips_already_stored_lfs() {
    let d = tempfile::tempdir().unwrap();
    let (items, _) = two_files(d.path());
    let oid = sha256_file(&items[1].local).unwrap();
    let batch = json!({"transfer": "basic", "objects": [{"oid": oid, "size": 10}]});
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200).body(PREUPLOAD),
            Canned::new(
                "POST",
                "/datasets/Rggroups/x.git/info/lfs/objects/batch",
                200,
            )
            .body(batch.to_string()),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    let report = hub_for(&a).upload("Rggroups/x", &items, "m").unwrap();
    assert_eq!(report.lfs_skipped, 1);
    let reqs = a.requests();
    assert!(reqs.iter().all(|r| r.method != "PUT"));
    let lines = ndjson(find(&reqs, "POST", "/api/datasets/Rggroups/x/commit/main")[0]);
    assert_eq!(lines[2]["key"], "lfsFile");
}

#[test]
fn upload_skips_should_ignore_files() {
    let d = tempfile::tempdir().unwrap();
    let (items, _) = two_files(d.path());
    let pre = r#"{"files":[{"path":"s/a.txt","uploadMode":"regular","shouldIgnore":true},{"path":"s/big.bin","uploadMode":"regular","shouldIgnore":false}]}"#;
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200).body(pre),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    let report = hub_for(&a).upload("Rggroups/x", &items, "m").unwrap();
    assert_eq!(report.files, 1);
    let lines = ndjson(
        find(
            &a.requests(),
            "POST",
            "/api/datasets/Rggroups/x/commit/main",
        )[0],
    );
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1]["value"]["path"], "s/big.bin");
}

#[test]
fn verify_href_off_owner_path_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let (items, _) = two_files(d.path());
    let oid = sha256_file(&items[1].local).unwrap();
    let batch = json!({"transfer": "basic", "objects": [{"oid": oid, "size": 10, "actions": {
        "upload": {"href": "{base}/put/big"},
        "verify": {"href": "{base}/elsewhere/verify"}}}]});
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/api/datasets/Rggroups/x/preupload/main", 200).body(PREUPLOAD),
            Canned::new(
                "POST",
                "/datasets/Rggroups/x.git/info/lfs/objects/batch",
                200,
            )
            .body(batch.to_string()),
            Canned::new("PUT", "/put/big", 200),
            Canned::new("POST", "/api/datasets/Rggroups/x/commit/main", 200),
        ],
    );
    let e = hub_for(&a).upload("Rggroups/x", &items, "m");
    assert!(
        matches!(
            e,
            Err(HubError::Http(HttpError::Key(KeyError::NotAllowed { .. })))
        ),
        "{e:?}"
    );
    assert!(
        find(
            &a.requests(),
            "POST",
            "/api/datasets/Rggroups/x/commit/main"
        )
        .is_empty()
    );
}

#[test]
fn not_private_message() {
    assert_eq!(
        HubError::NotPrivate("Rggroups/x".into()).to_string(),
        "Rggroups/x is not private: not uploading"
    );
}
