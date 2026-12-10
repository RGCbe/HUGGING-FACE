use std::process::Command;

fn vid() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vid"))
}

#[test]
fn version_prints_name_version_and_tree() {
    let out = vid().arg("version").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(
        s.starts_with(&format!("vid {} (tree ", env!("CARGO_PKG_VERSION"))),
        "{s}"
    );
}

#[test]
fn version_tree_is_40_hex_or_unknown() {
    let out = vid().args(["version", "--tree"]).output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let t = s.trim();
    assert!(
        t == "unknown" || (t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit())),
        "{t}"
    );
}

#[test]
fn work_push_refuses_other_owner_without_network() {
    let out = vid()
        .args(["work", "push", "--repo", "someone/x", "--dir", "."])
        .env("HTTPS_PROXY", "http://127.0.0.1:9") // any network attempt would fail differently
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        err.trim(),
        "error: only the owner's datasets (Rggroups/...) are allowed"
    );
}
