use std::time::Duration;
use testserver::{Canned, TestServer};
use vidcore::http::{Http, HttpError, HttpOptions, Req};
use vidcore::secrets::{Auth, KeyRule, KeyRules, Secret};

const VALUE: &str = "secret-value-1234";

/// Key "T" may go to http://127.0.0.1:<port>/ok/ only.
fn http_for(server: &TestServer) -> Http {
    let rule = KeyRule {
        env: "T".into(),
        scheme: "http".into(),
        host: "127.0.0.1".into(),
        port: Some(server.port()),
        path_prefixes: vec!["/ok/".into()],
        auth: Auth::Bearer,
    };
    let keys = KeyRules::from_pairs(vec![(rule, Secret::new(VALUE.into()))]);
    Http::with_options(
        keys,
        HttpOptions {
            retries: 3,
            backoff: Duration::from_millis(10),
            timeout: Duration::from_secs(20),
        },
    )
    .unwrap()
}

#[test]
fn key_attached_on_allowed_path() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/ok/a", 200).body("hi")],
    );
    let r = http_for(&s)
        .send(Req::get(&format!("{}/ok/a", s.base())).unwrap().key("T"))
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(
        s.requests()[0].header("authorization"),
        Some("Bearer secret-value-1234")
    );
}

#[test]
fn key_refused_on_other_path_sends_nothing() {
    let s = TestServer::start("127.0.0.1", vec![Canned::new("GET", "/no/a", 200)]);
    let e = http_for(&s).send(Req::get(&format!("{}/no/a", s.base())).unwrap().key("T"));
    assert!(matches!(e, Err(HttpError::Key(_))));
    assert!(s.requests().is_empty());
}

#[test]
fn redirect_to_other_host_drops_key() {
    let b = TestServer::start(
        "localhost",
        vec![Canned::new("GET", "/ok/file", 200).body("data")],
    );
    let a = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/ok/start", 302)
                .header("Location", &format!("{}/ok/file", b.base())),
        ],
    );
    let r = http_for(&a)
        .send(
            Req::get(&format!("{}/ok/start", a.base()))
                .unwrap()
                .key("T"),
        )
        .unwrap();
    assert_eq!(r.bytes().unwrap(), b"data");
    assert!(a.requests()[0].header("authorization").is_some());
    assert_eq!(b.requests().len(), 1);
    assert_eq!(b.requests()[0].header("authorization"), None);
}

#[test]
fn relative_redirect_on_same_host_keeps_key_when_allowed() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/ok/start", 307).header("Location", "/ok/next"),
            Canned::new("GET", "/ok/next", 200).body("x"),
        ],
    );
    let r = http_for(&s)
        .send(
            Req::get(&format!("{}/ok/start", s.base()))
                .unwrap()
                .key("T"),
        )
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(
        s.requests()[1].header("authorization"),
        Some("Bearer secret-value-1234")
    );
}

#[test]
fn retries_get_on_503_then_succeeds() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/ok/r", 503),
            Canned::new("GET", "/ok/r", 200).body("fine"),
        ],
    );
    let r = http_for(&s)
        .send(Req::get(&format!("{}/ok/r", s.base())).unwrap())
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(s.requests().len(), 2);
}

#[test]
fn post_is_not_retried() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/ok/p", 503),
            Canned::new("POST", "/ok/p", 200),
        ],
    );
    let r = http_for(&s)
        .send(
            Req::post(&format!("{}/ok/p", s.base()))
                .unwrap()
                .bytes("text/plain", b"x".to_vec()),
        )
        .unwrap();
    assert_eq!(r.status(), 503);
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn status_error_is_redacted() {
    // GET is retried 3 times after the first try, so every try gets the same 500.
    let e500 = Canned::new("GET", "/ok/e", 500).body("echo secret-value-1234");
    let s = TestServer::start(
        "127.0.0.1",
        vec![e500.clone(), e500.clone(), e500.clone(), e500],
    );
    let r = http_for(&s)
        .send(
            Req::get(&format!("{}/ok/e?x=1", s.base()))
                .unwrap()
                .key("T"),
        )
        .unwrap();
    match r.ok() {
        Err(HttpError::Status { status, url, body }) => {
            assert_eq!(status, 500);
            assert!(!url.contains("x=1"), "{url}");
            assert!(body.contains("[redacted:T]"), "{body}");
            assert!(!body.contains("secret-value"), "{body}");
        }
        other => panic!(
            "expected a status error, got {:?}",
            other.map(|r| r.status())
        ),
    }
}

#[test]
fn save_to_leaves_no_part_file_on_error() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/ok/f", 200)
                .header("Content-Length", "100")
                .body("0123456789"),
        ],
    );
    let dir = tempfile::tempdir().unwrap();
    let dst = dir.path().join("out.bin");
    let r = http_for(&s)
        .send(Req::get(&format!("{}/ok/f", s.base())).unwrap())
        .unwrap();
    assert!(r.save_to(&dst).is_err());
    assert!(!dst.exists());
    assert!(!dir.path().join("out.bin.part").exists());
}

#[test]
fn save_to_writes_whole_file() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/ok/f", 200).body("0123456789")],
    );
    let dir = tempfile::tempdir().unwrap();
    let dst = dir.path().join("out.bin");
    let r = http_for(&s)
        .send(Req::get(&format!("{}/ok/f", s.base())).unwrap())
        .unwrap();
    assert_eq!(r.save_to(&dst).unwrap(), 10);
    assert_eq!(std::fs::read(&dst).unwrap(), b"0123456789");
}

#[test]
fn file_part_sends_exact_range() {
    let s = TestServer::start("127.0.0.1", vec![Canned::new("PUT", "/ok/put", 200)]);
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("f.txt");
    std::fs::write(&f, "0123456789").unwrap();
    let r = http_for(&s)
        .send(
            Req::put(&format!("{}/ok/put", s.base()))
                .unwrap()
                .file_part(&f, 2, 5),
        )
        .unwrap();
    assert_eq!(r.status(), 200);
    let rec = &s.requests()[0];
    assert_eq!(rec.body, b"23456");
    assert_eq!(rec.header("content-length"), Some("5"));
}

#[test]
fn json_body_has_content_type() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("POST", "/ok/j", 200).body(r#"{"a":1}"#)],
    );
    let r = http_for(&s)
        .send(
            Req::post(&format!("{}/ok/j", s.base()))
                .unwrap()
                .json(&serde_json::json!({"x": true})),
        )
        .unwrap();
    let v: serde_json::Value = r.json().unwrap();
    assert_eq!(v["a"], 1);
    let rec = &s.requests()[0];
    assert_eq!(rec.header("content-type"), Some("application/json"));
    assert_eq!(rec.body, br#"{"x":true}"#);
}

#[test]
#[ignore = "live: needs HF_TOKEN and network"]
fn live_hf_whoami() {
    let http = Http::new(KeyRules::from_env()).unwrap();
    let r = http
        .send(
            Req::get("https://huggingface.co/api/whoami-v2")
                .unwrap()
                .key("HF_TOKEN"),
        )
        .unwrap()
        .ok()
        .unwrap();
    let v: serde_json::Value = r.json().unwrap();
    println!("name: {}", v["name"]);
    assert_eq!(v["name"], "Rggroups");
}

#[test]
fn status_error_redacts_a_key_across_the_300_byte_cut() {
    // The key starts at byte 290, so cutting the body before redacting would leave its first 10 bytes.
    let body = format!("{}{VALUE} and more", "x".repeat(290));
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/ok/cut", 401).body(body)],
    );
    let r = http_for(&s)
        .send(Req::get(&format!("{}/ok/cut", s.base())).unwrap().key("T"))
        .unwrap();
    match r.ok() {
        Err(HttpError::Status { status, body, .. }) => {
            assert_eq!(status, 401);
            assert!(!body.contains(&VALUE[..6]), "{body}");
            assert!(body.len() <= 300, "{}", body.len());
            assert!(body.starts_with("xxxxxxxxxx"), "{body}");
        }
        other => panic!(
            "expected a status error, got {:?}",
            other.map(|r| r.status())
        ),
    }
}
