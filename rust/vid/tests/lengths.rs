use std::process::Command;

/// SECONDS that is not a length stops sfx, music and score with exit 1 and a clear message. NaN used to write an
/// empty file and exit 0; inf used to panic.
#[test]
fn cli_rejects_seconds_that_are_not_a_length() {
    let d = tempfile::tempdir().unwrap();
    let ev = d.path().join("ev.json");
    std::fs::write(&ev, "[]").unwrap();
    let out = d.path().join("out.wav");
    for bad in ["nan", "inf"] {
        let cases: [Vec<&std::ffi::OsStr>; 3] = [
            vec![
                "sfx".as_ref(),
                ev.as_os_str(),
                bad.as_ref(),
                out.as_os_str(),
            ],
            vec!["music".as_ref(), out.as_os_str(), bad.as_ref()],
            vec!["score".as_ref(), out.as_os_str(), bad.as_ref()],
        ];
        for args in cases {
            let o = Command::new(env!("CARGO_BIN_EXE_vid"))
                .args(&args)
                .output()
                .unwrap();
            let err = String::from_utf8_lossy(&o.stderr);
            assert_eq!(o.status.code(), Some(1), "{args:?}: {err}");
            assert!(
                err.contains("SECONDS must be a length of 0 seconds or more"),
                "{args:?}: {err}"
            );
            assert!(!out.exists(), "{args:?} wrote a file");
        }
    }
}
