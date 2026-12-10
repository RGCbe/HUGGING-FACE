use reqwest::Url;
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use testserver::{Canned, Recorded, TestServer};
use vid::voice::{Eleven, VoiceOptions, act, parse_sections, run_voice};
use vidcore::http::{Http, HttpOptions};
use vidcore::secrets::{KeyRules, Secret, default_rules};

const KEY: &str = "sk_test_value_0123456789abcdef";
const OWN_VOICE: &str =
    r#"{"voices":[{"voice_id":"V1","name":"Manoj kumar T","category":"cloned"}]}"#;

/// An Eleven on the test server, with ELEVENLABS_API_KEY allowed there the way the real rule allows api.elevenlabs.io.
fn eleven_for(s: &TestServer) -> Eleven {
    let mut rule = default_rules()
        .into_iter()
        .find(|r| r.env == "ELEVENLABS_API_KEY")
        .unwrap();
    rule.scheme = "http".into();
    rule.host = "127.0.0.1".into();
    rule.port = Some(s.port());
    let keys = KeyRules::from_pairs(vec![(rule, Secret::new(KEY.into()))]);
    let opts = HttpOptions {
        retries: 0,
        backoff: Duration::from_millis(10),
        timeout: Duration::from_secs(20),
    };
    Eleven::new(
        Http::with_options(keys, opts).unwrap(),
        Url::parse(&format!("{}/v1/", s.base())).unwrap(),
    )
    .retry(5, Duration::from_millis(10))
}

fn opts() -> VoiceOptions {
    VoiceOptions {
        backoff: Duration::from_millis(10),
        ..VoiceOptions::default()
    }
}

fn pieces(dir: &Path, text: &str) -> std::path::PathBuf {
    let p = dir.join("pieces.txt");
    std::fs::write(&p, text).unwrap();
    p
}

fn posts(reqs: &[Recorded]) -> usize {
    reqs.iter().filter(|r| r.method == "POST").count()
}

#[test]
fn defaults_are_the_owners_pick() {
    let o = VoiceOptions::default();
    assert_eq!(
        (o.seed, o.voice.as_str(), o.model.as_str()),
        (7, "Manoj kumar T", "eleven_v4")
    );
    assert_eq!((o.stability, o.similarity, o.tries), (0.3, 0.9, 5));
    assert_eq!(o.backoff, Duration::from_secs(3));
    assert_eq!(vid::voice::ELEVEN_API, "https://api.elevenlabs.io/v1/");
}

#[test]
fn act_maps_tags() {
    assert_eq!(
        act("[funny] Rank F."),
        ("[playful] Rank F.".into(), Some("funny".into()))
    );
    assert_eq!(act("[odd] Hi"), ("Hi".into(), Some("odd".into())));
    assert_eq!(act("Hi"), ("Hi".into(), None));
    // only a tag at the very start counts
    assert_eq!(act("Hi [warm] there"), ("Hi [warm] there".into(), None));
}

#[test]
fn parse_sections_trims() {
    assert_eq!(parse_sections("1, 3").unwrap(), vec![1, 3]);
    assert!(parse_sections("").is_err());
    assert!(parse_sections("a").is_err());
    assert!(parse_sections("1,,3").is_err());
}

#[test]
fn writes_one_wav_per_section() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/v1/voices", 200).body(OWN_VOICE),
            Canned::new("POST", "/v1/text-to-speech/V1", 200).body(vec![7u8; 4800]),
        ],
    );
    let d = tempfile::tempdir().unwrap();
    let p = pieces(d.path(), "one\n\n[warm] two\n");
    let out = d.path().join("out");
    let mut log = Vec::new();
    run_voice(&eleven_for(&s), &p, &out, &[2], &opts(), &mut log).unwrap();

    let wav = std::fs::read(out.join("sec_02.wav")).unwrap();
    assert_eq!(wav.len(), 44 + 4800);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1); // mono
    assert_eq!(
        u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
        24000
    );
    assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16);
    assert!(wav[44..].iter().all(|&b| b == 7));
    assert!(!out.join("sec_01.wav").exists());

    let reqs = s.requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(
        reqs[1].path,
        "/v1/text-to-speech/V1?output_format=pcm_24000"
    );
    let body: Value = serde_json::from_slice(&reqs[1].body).unwrap();
    assert_eq!(
        body,
        json!({"text":"[warmly] two","model_id":"eleven_v4","seed":7,
               "voice_settings":{"stability":0.3,"similarity_boost":0.9}})
    );
    for r in &reqs {
        assert_eq!(r.header("xi-api-key"), Some(KEY));
    }
    assert_eq!(
        String::from_utf8(log).unwrap(),
        "section 2: 0.1s in 0s (eleven eleven_v4, seed 7, warm)\n"
    );
}

#[test]
fn busy_answers_are_retried() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/v1/voices", 200).body(OWN_VOICE),
            Canned::new("POST", "/v1/text-to-speech/V1", 503),
            Canned::new("POST", "/v1/text-to-speech/V1", 429),
            Canned::new("POST", "/v1/text-to-speech/V1", 200).body(vec![0u8; 480]),
        ],
    );
    let d = tempfile::tempdir().unwrap();
    let p = pieces(d.path(), "one\n");
    let mut log = Vec::new();
    run_voice(&eleven_for(&s), &p, d.path(), &[1], &opts(), &mut log).unwrap();
    assert_eq!(posts(&s.requests()), 3);
    assert_eq!(
        std::fs::metadata(d.path().join("sec_01.wav"))
            .unwrap()
            .len(),
        44 + 480
    );
}

#[test]
fn gives_up_after_tries() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("POST", "/v1/text-to-speech/V1", 503).body("busy"),
            Canned::new("POST", "/v1/text-to-speech/V1", 503).body("busy"),
            Canned::new("POST", "/v1/text-to-speech/V1", 200),
        ],
    );
    let o = VoiceOptions { tries: 2, ..opts() };
    let e = eleven_for(&s)
        .speak("V1", "hi", &o)
        .unwrap_err()
        .to_string();
    assert_eq!(e, "ElevenLabs /text-to-speech/V1: HTTP 503 busy");
    assert_eq!(posts(&s.requests()), 2);
}

#[test]
fn unauthorised_stops_without_the_key() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/v1/voices", 200).body(OWN_VOICE),
            // a server that echoes the key back must not get it printed
            Canned::new("POST", "/v1/text-to-speech/V1", 401).body(format!("invalid key {KEY}")),
            Canned::new("POST", "/v1/text-to-speech/V1", 200),
        ],
    );
    let d = tempfile::tempdir().unwrap();
    let p = pieces(d.path(), "one\n");
    let mut log = Vec::new();
    let e = run_voice(&eleven_for(&s), &p, d.path(), &[1], &opts(), &mut log)
        .unwrap_err()
        .to_string();
    assert!(
        e.starts_with("ElevenLabs /text-to-speech/V1: HTTP 401 invalid key"),
        "{e}"
    );
    assert!(!e.contains(KEY), "{e}");
    assert_eq!(posts(&s.requests()), 1);
    assert!(!d.path().join("sec_01.wav").exists());
    assert!(log.is_empty());
}

#[test]
fn unknown_voice_lists_own_voices() {
    let list = r#"{"voices":[{"voice_id":"P","name":"Rachel","category":"premade"},
                             {"voice_id":"O","name":"Other","category":"cloned"}]}"#;
    let s = TestServer::start(
        "127.0.0.1",
        vec![
            Canned::new("GET", "/v1/voices", 200).body(list),
            Canned::new("GET", "/v1/voices", 200).body(list),
            Canned::new("GET", "/v1/voices", 200).body(list),
        ],
    );
    let e = eleven_for(&s);
    let err = e.voice_id("Manoj kumar T").unwrap_err().to_string();
    assert_eq!(
        err,
        r#"no voice named "Manoj kumar T" in this ElevenLabs account: ["Other"]"#
    );
    assert_eq!(e.voice_id("  other ").unwrap(), "O"); // trimmed, any case
    assert_eq!(e.voice_id("P").unwrap(), "P"); // or the id itself
}

#[test]
fn section_past_the_end_sends_nothing() {
    let s = TestServer::start(
        "127.0.0.1",
        vec![Canned::new("GET", "/v1/voices", 200).body(OWN_VOICE)],
    );
    let d = tempfile::tempdir().unwrap();
    let p = pieces(d.path(), "one\n\ntwo\n");
    let mut log = Vec::new();
    let e = eleven_for(&s);
    let err = run_voice(&e, &p, d.path(), &[1, 3], &opts(), &mut log)
        .unwrap_err()
        .to_string();
    assert_eq!(err, "section 3 is not in PIECES (2 lines)");
    let err = run_voice(&e, &p, d.path(), &[0], &opts(), &mut log)
        .unwrap_err()
        .to_string();
    assert_eq!(err, "section 0 is not in PIECES (2 lines)");
    assert_eq!(s.requests().len(), 0);
}

#[test]
fn cli_stops_before_any_request() {
    let d = tempfile::tempdir().unwrap();
    let p = pieces(d.path(), "one\n");
    let run = |sections: &str| {
        Command::new(env!("CARGO_BIN_EXE_vid"))
            .args(["voice", p.to_str().unwrap(), d.path().to_str().unwrap()])
            .args(["--sections", sections])
            .env_remove("ELEVENLABS_API_KEY")
            .output()
            .unwrap()
    };
    let o = run("1");
    assert!(!o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stderr).trim_end(),
        "error: ELEVENLABS_API_KEY is not set: add it in the cloud environment's settings \
         (a new session picks it up). Never paste it into the chat."
    );
    let o = run("one");
    assert!(!o.status.success());
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("--sections"),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(!d.path().join("sec_01.wav").exists());
}
