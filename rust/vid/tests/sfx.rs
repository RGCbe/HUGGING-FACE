use std::process::Command;
use vid::sfx::{SR, sound, track};
use vidcore::events::Event;

fn ev(t: f64, kind: &str) -> Event {
    Event {
        t,
        kind: kind.into(),
        mood: None,
        name: None,
    }
}

#[test]
fn sounds_have_python_lengths() {
    let lens: Vec<usize> = ["pop", "stamp", "whoosh", "ding"]
        .iter()
        .map(|k| sound(k).unwrap().len())
        .collect();
    assert_eq!(lens, [3087, 7056, 19845, 39690]);
    assert!(sound("punch").is_none());
}

#[test]
fn pop_and_ding_follow_the_formula() {
    let pop = sound("pop").unwrap();
    assert!((pop[0] - 0.070_332).abs() < 1e-5, "{}", pop[0]); // 0.55·sin(2π·900/44100)
    let ding = sound("ding").unwrap();
    assert_eq!(ding[0], 0.0);
    assert!(ding.iter().all(|x| x.abs() <= 0.49)); // 0.35 + 0.1 + 0.04
}

#[test]
fn noise_sounds_are_seeded() {
    assert_eq!(sound("stamp"), sound("stamp"));
    assert_eq!(sound("whoosh"), sound("whoosh"));
    let peak = sound("stamp")
        .unwrap()
        .iter()
        .fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.3 && peak < 0.95, "{peak}");
}

#[test]
fn track_places_cuts_and_skips() {
    assert_eq!(SR, 44_100);
    let pop = sound("pop").unwrap();
    let t = track(
        &[
            ev(0.5, "pop"),
            ev(0.95, "ding"),
            ev(5.0, "pop"),
            ev(-1.0, "pop"),
            ev(0.1, "punch"),
        ],
        1.0,
    );
    assert_eq!(t.len(), 44_100);
    assert_eq!(t[22_050], pop[0]);
    // nothing before the first sound: the punch, the late pop and the negative pop placed nothing
    assert!(t[..22_050].iter().all(|&x| x == 0.0));
    // the ding is cut at the end of the track
    let ding = sound("ding").unwrap();
    assert_eq!(t[41_895], ding[0]);
    assert_eq!(t[44_099], ding[44_099 - 41_895]);
}

#[test]
fn cli_writes_mono_wav() {
    let d = tempfile::tempdir().unwrap();
    let evp = d.path().join("ev.json");
    std::fs::write(
        &evp,
        r#"[{"t":0.5,"kind":"pop"},{"t":1,"kind":"whoosh"},{"t":1.2,"kind":"punch"}]"#,
    )
    .unwrap();
    let out = d.path().join("out.wav");
    let o = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("sfx")
        .arg(&evp)
        .arg("2")
        .arg(&out)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!("wrote {}\n", out.display())
    );
    let b = std::fs::read(&out).unwrap();
    assert_eq!(b.len(), 44 + 2 * 88_200);
    assert_eq!(u16::from_le_bytes([b[22], b[23]]), 1);
    assert_eq!(u32::from_le_bytes(b[24..28].try_into().unwrap()), 44_100);
}
