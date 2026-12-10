use std::path::PathBuf;
use std::process::Command;
use vid::score::{ScoreOptions, Stretch, check_names, level, render_score, stretches};
use vidcore::events::Event;

const SR: usize = 44_100;

/// The sound font, which the tests need: they fail rather than skip when it is missing.
fn opts(seed: u64) -> ScoreOptions {
    let o = ScoreOptions {
        seed,
        ..ScoreOptions::default()
    };
    assert_eq!(o.sf2, PathBuf::from("/usr/share/sounds/sf2/FluidR3_GM.sf2"));
    assert!(
        o.sf2.exists(),
        "install fluid-soundfont-gm (apt-get install -y fluid-soundfont-gm)"
    );
    o
}

fn mood(t: f64, m: &str) -> Event {
    Event {
        t,
        kind: "mood".into(),
        mood: Some(m.into()),
        name: None,
    }
}
fn sting_at(t: f64, n: &str) -> Event {
    Event {
        t,
        kind: "sting".into(),
        mood: None,
        name: Some(n.into()),
    }
}
fn st(t0: f64, t1: f64, m: &str) -> Stretch {
    Stretch {
        t0,
        t1,
        mood: m.into(),
    }
}
fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0f32, |p, v| p.max(v.abs()))
}

#[test]
fn stretches_fold_short_and_repeated_moods() {
    let ev = [
        mood(0.0, "suspense"),
        mood(10.0, "curious"),
        mood(11.5, "sad"),
        mood(20.0, "sad"),
    ];
    assert_eq!(
        stretches(&ev, 30.0),
        [st(0.0, 11.5, "suspense"), st(11.5, 30.0, "sad")]
    );
}

#[test]
fn no_mood_events_is_playful() {
    assert_eq!(stretches(&[], 12.0), [st(0.0, 12.0, "playful")]);
    assert_eq!(
        stretches(&[sting_at(3.0, "tada")], 12.0),
        [st(0.0, 12.0, "playful")]
    );
}

#[test]
fn late_first_cue_starts_at_zero() {
    assert_eq!(stretches(&[mood(5.0, "sad")], 20.0), [st(0.0, 20.0, "sad")]);
}

#[test]
fn unknown_names_stop_before_rendering() {
    let o = ScoreOptions {
        seed: 1,
        sf2: "/nonexistent/font.sf2".into(),
    };
    let ev = [mood(0.0, "spooky"), sting_at(1.0, "tada")];
    let Err(e) = render_score(10.0, &ev, &o) else {
        panic!("must fail")
    };
    let e = e.to_string();
    assert_eq!(
        e,
        "unknown moods or stings: spooky; use playful, curious, sneaky, suspense, dramatic, triumphant, sad, \
warm, silence, beat, beat_warm and rimshot, wahwah, tada, hit"
    );
    assert!(
        check_names(&[sting_at(1.0, "kazoo"), mood(0.0, "spooky")])
            .unwrap_err()
            .to_string()
            .starts_with("unknown moods or stings: kazoo, spooky; use ")
    );
    assert!(check_names(&[mood(0.0, "sad"), sting_at(1.0, "hit")]).is_ok());
    // a good name and a missing font: the font is named
    let Err(e) = render_score(10.0, &[], &o) else {
        panic!("must fail")
    };
    let e = e.to_string();
    assert_eq!(
        e,
        "sound font not found: /nonexistent/font.sf2 (install fluid-soundfont-gm)"
    );
}

#[test]
fn level_sets_rms() {
    let mut a = vec![0.5f32; 2000];
    level(&mut a, -20.0);
    let rms = (a.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / a.len() as f64).sqrt();
    assert!((rms - 0.1).abs() < 1e-6, "{rms}");
    let mut z = vec![0.0f32; 100];
    level(&mut z, -20.0);
    assert!(z.iter().all(|&x| x == 0.0));
}

#[test]
fn score_length_and_peak() {
    let s = render_score(12.0, &[mood(0.0, "playful"), mood(6.0, "sad")], &opts(1)).unwrap();
    assert_eq!(s.music.len(), (13 * SR) * 2);
    let p = peak(&s.music);
    assert!(p <= 0.9 + 1e-6 && p > 0.3, "{p}");
    assert!(s.stings.is_none());
    assert_eq!(s.log.len(), 2);
}

#[test]
fn same_seed_same_audio() {
    let a = render_score(4.0, &[], &opts(1)).unwrap().music;
    assert_eq!(a, render_score(4.0, &[], &opts(1)).unwrap().music);
}

#[test]
fn stings_land_on_time() {
    let s = render_score(4.0, &[sting_at(2.0, "rimshot")], &opts(1)).unwrap();
    let st = s.stings.expect("stings track");
    assert_eq!(st.len(), s.music.len());
    let before = &st[..(1.9 * SR as f64) as usize * 2];
    assert!(peak(before) < 1e-4, "{}", peak(before));
    let p = peak(&st);
    assert!(p > 0.1 && p <= 0.95, "{p}");
}

#[test]
fn short_score_does_not_panic() {
    let s = render_score(1.5, &[], &opts(1)).unwrap();
    assert_eq!(s.music.len(), (2.5 * SR as f64) as usize * 2);
}

#[test]
fn cli_writes_music_and_stings() {
    let d = tempfile::tempdir().unwrap();
    let ev = d.path().join("ev.json");
    std::fs::write(&ev, r#"[{"t":1.0,"kind":"sting","name":"tada"}]"#).unwrap();
    let out = d.path().join("out.wav");
    let o = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("score")
        .arg(&out)
        .arg("5")
        .arg("--events")
        .arg(&ev)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(
        text.contains("     0.0-   5.0s playful at 112 bpm\n"),
        "{text}"
    );
    assert!(
        text.ends_with(&format!("wrote {} and its stings\n", out.display())),
        "{text}"
    );
    assert!(out.exists());
    assert!(d.path().join("out_stings.wav").exists());
}

#[test]
fn stings_at_the_edges_stay_inside() {
    // The track is 7 s (6 s + 1 s to ring out): -1 s and 7 s are skipped, 5.9 s is cut at the end.
    let ev = [
        sting_at(-1.0, "rimshot"),
        sting_at(5.9, "rimshot"),
        sting_at(7.0, "rimshot"),
    ];
    let s = render_score(6.0, &ev, &opts(1)).unwrap();
    let st = s.stings.expect("stings track");
    assert_eq!(st.len(), 7 * SR * 2);
    let before = &st[..(5.8 * SR as f64) as usize * 2];
    assert!(peak(before) < 1e-4, "{}", peak(before));
    let p = peak(&st);
    assert!(p > 0.1 && p <= 0.95, "{p}");
}

#[test]
fn cli_removes_old_stings_when_there_are_none() {
    // An old <OUT>_stings.wav would otherwise be mixed into the new video at the old times.
    let d = tempfile::tempdir().unwrap();
    let ev = d.path().join("ev.json");
    std::fs::write(&ev, r#"[{"t":1.0,"kind":"sting","name":"tada"}]"#).unwrap();
    let out = d.path().join("out.wav");
    let run = |events: Option<&std::path::Path>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vid"));
        c.arg("score").arg(&out).arg("3");
        if let Some(e) = events {
            c.arg("--events").arg(e);
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    };
    run(Some(&ev));
    assert!(d.path().join("out_stings.wav").exists());
    let text = run(None);
    assert!(
        text.ends_with(&format!("wrote {}\n", out.display())),
        "{text}"
    );
    assert!(!d.path().join("out_stings.wav").exists());
}
