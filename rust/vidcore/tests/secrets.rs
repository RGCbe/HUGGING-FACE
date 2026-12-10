use reqwest::Url;
use vidcore::secrets::{KeyError, KeyRules, Secret, default_rules};

const HF: &str = "hf_test_value_123456";

fn u(s: &str) -> Url {
    Url::parse(s).unwrap()
}

/// Default rules, with test values for HF_TOKEN, ELEVENLABS_API_KEY and YT_CLIENT_SECRET.
fn k() -> KeyRules {
    let pairs = default_rules()
        .into_iter()
        .filter_map(|r| {
            let v = match r.env.as_str() {
                "HF_TOKEN" => HF,
                "ELEVENLABS_API_KEY" => "eleven_test_value_987",
                "YT_CLIENT_SECRET" => "yt_secret_test_value_555",
                _ => return None,
            };
            Some((r, Secret::new(v.to_string())))
        })
        .collect();
    KeyRules::from_pairs(pairs)
}

#[test]
fn hf_token_allowed_on_owner_dataset() {
    assert!(k().allowed(
        "HF_TOKEN",
        &u("https://huggingface.co/api/datasets/Rggroups/manoj-explains-work")
    ));
}

#[test]
fn hf_token_refused_elsewhere() {
    let k = k();
    for bad in [
        "https://huggingface.co/api/datasets/someone/x",
        "https://huggingface.co/api/datasets/RggroupsEvil/x",
        "https://huggingface.co/api/datasets/Rggroups/../other/x",
        "https://huggingface.co/api/datasets/Rggroups/%2e%2e/other",
        "http://huggingface.co/api/datasets/Rggroups/x",
        "https://huggingface.co:8443/api/datasets/Rggroups/x",
        "https://cdn-lfs.huggingface.co/Rggroups/x",
        "https://huggingface.co.evil.com/Rggroups/x",
        "https://rggroups-pictures.hf.space/x",
    ] {
        assert!(!k.allowed("HF_TOKEN", &u(bad)), "{bad}");
    }
}

#[test]
fn host_case_ignored() {
    assert!(k().allowed(
        "HF_TOKEN",
        &u("https://HuggingFace.co/datasets/Rggroups/x/resolve/main/a")
    ));
}

#[test]
fn secret_debug_and_display_redacted() {
    let s = Secret::new(HF.to_string());
    assert_eq!(format!("{s:?}"), "[redacted]");
    assert_eq!(format!("{s}"), "[redacted]");
}

#[test]
fn auth_header_bearer_is_sensitive() {
    let (n, v) = k()
        .auth_header("HF_TOKEN", &u("https://huggingface.co/api/whoami-v2"))
        .unwrap();
    assert_eq!(n, "authorization");
    assert!(v.is_sensitive());
    assert_eq!(v.to_str().unwrap(), format!("Bearer {HF}"));
}

#[test]
fn elevenlabs_uses_its_header() {
    let (n, v) = k()
        .auth_header(
            "ELEVENLABS_API_KEY",
            &u("https://api.elevenlabs.io/v1/voices"),
        )
        .unwrap();
    assert_eq!(n, "xi-api-key");
    assert!(v.is_sensitive());
    assert_eq!(v.to_str().unwrap(), "eleven_test_value_987");
}

#[test]
fn youtube_secret_is_body_only() {
    let k = k();
    let token_url = u("https://oauth2.googleapis.com/token");
    assert!(matches!(
        k.auth_header("YT_CLIENT_SECRET", &token_url),
        Err(KeyError::NotAHeader(_))
    ));
    assert!(k.secret_for("YT_CLIENT_SECRET", &token_url).is_ok());
    assert!(
        k.secret_for("YT_CLIENT_SECRET", &u("https://www.googleapis.com/token"))
            .is_err()
    );
}

#[test]
fn unset_key_is_error() {
    let k = KeyRules::from_pairs(vec![]);
    assert!(matches!(
        k.secret_for("HF_TOKEN", &u("https://huggingface.co/api/whoami-v2")),
        Err(KeyError::NotSet(_))
    ));
}

#[test]
fn unknown_key_name_has_no_rule() {
    assert!(matches!(
        k().secret_for("SOMETHING_ELSE", &u("https://example.com/")),
        Err(KeyError::NoRule(_))
    ));
}

#[test]
fn redact_replaces_values() {
    assert_eq!(
        k().redact(&format!("got {HF}!")),
        "got [redacted:HF_TOKEN]!"
    );
}

#[test]
fn found_in_finds_value_in_bytes() {
    let k = k();
    assert_eq!(
        k.found_in(format!("x={HF}\n").as_bytes()),
        Some("HF_TOKEN".to_string())
    );
    assert_eq!(k.found_in(b"nothing"), None);
}

#[test]
fn errors_never_contain_value() {
    let e = k()
        .secret_for("HF_TOKEN", &u("https://evil.com/"))
        .unwrap_err();
    assert!(matches!(e, KeyError::NotAllowed { .. }));
    assert!(!e.to_string().contains("hf_test_value"), "{e}");
}

#[test]
fn scan_vars_cover_unruled_keys_but_are_never_sent() {
    let k = KeyRules::from_pairs(vec![]).with_scan_vars(vec![
        (
            "CF_2_Secret_Access_Key".to_string(),
            "r2-secret-value-0123456789".to_string(),
        ),
        (
            "GROQ_API_KEY".to_string(),
            " gsk_test_value_0123456789\n".to_string(),
        ),
    ]);
    assert_eq!(
        k.found_in(b"export X=r2-secret-value-0123456789;"),
        Some("CF_2_Secret_Access_Key".to_string())
    );
    assert_eq!(
        k.found_in(b"gsk_test_value_0123456789"),
        Some("GROQ_API_KEY".to_string())
    );
    assert_eq!(
        k.redact("a gsk_test_value_0123456789 b"),
        "a [redacted:GROQ_API_KEY] b"
    );
    assert!(
        k.secret_for("GROQ_API_KEY", &u("https://api.groq.com/v1/x"))
            .is_err()
    );
}

#[test]
fn scan_vars_skip_paths_short_values_and_plain_names() {
    let vars = [
        ("HOME", "/root/some/long/home/path"),
        ("SSL_CERT_FILE", "ca-bundle-file-name.crt"),
        ("SESSION_TOKEN_FILE", "token-file-name-0123"),
        ("SSH_KEY", "~/.ssh/id_ed25519_long"),
        ("MAX_TOKENS", "32000"),
        ("GIT_CONFIG_KEY_0", "http.proxy.extra.setting"),
        ("GREETING", "hello-world-long-value"),
    ];
    let k = KeyRules::from_pairs(vec![])
        .with_scan_vars(vars.iter().map(|(n, v)| (n.to_string(), v.to_string())));
    for (_, v) in vars {
        assert_eq!(k.found_in(v.as_bytes()), None, "{v}");
    }
}
