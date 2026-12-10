use vid::score::compose::{MOODS, STINGS, chord, compose, in_scale, sting};
use vid::score::midi::{Midi, Note, vlq};
use vidcore::rng::Rng;

#[test]
fn vlq_matches_the_midi_spec() {
    assert_eq!(vlq(0), [0x00]);
    assert_eq!(vlq(0x7F), [0x7F]);
    assert_eq!(vlq(0x80), [0x81, 0x00]);
    assert_eq!(vlq(0x3FFF), [0xFF, 0x7F]);
    assert_eq!(vlq(0x4000), [0x81, 0x80, 0x00]);
}

#[test]
fn one_note_file_bytes() {
    let mut m = Midi::new(120.0);
    m.program(0, 45, 100);
    m.note(0, 1.0, 0.5, 60, 90);
    let mut want = b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk\0\0\0\x1c".to_vec();
    want.extend([
        0x00, 0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20, // tempo 500,000 µs
        0x00, 0xC0, 0x2D, 0x00, 0xB0, 0x07, 0x64, // program 45, volume 100
        0x83, 0x60, 0x90, 0x3C, 0x5A, // +480: note on 60, velocity 90
        0x81, 0x70, 0x80, 0x3C, 0x00, // +240: note off
        0x00, 0xFF, 0x2F, 0x00,
    ]);
    assert_eq!(m.to_bytes(), want);
}

#[test]
fn end_seconds_is_the_last_note_off() {
    let mut m = Midi::new(120.0);
    m.program(0, 45, 100);
    m.note(0, 1.0, 0.5, 60, 90);
    assert!((m.end_seconds() - 0.75).abs() < 1e-9, "{}", m.end_seconds());
    assert_eq!(Midi::new(120.0).end_seconds(), 0.0);
}

#[test]
fn bad_notes_skipped_and_velocity_clamped() {
    let mut m = Midi::new(100.0);
    m.note(0, 0.0, 1.0, 128, 90);
    m.note(0, 0.0, 1.0, -1, 90);
    m.note(0, 0.0, 0.0, 60, 90);
    m.note(0, 0.0, -1.0, 60, 90);
    m.note(0, 0.0, 1.0, 61, 200);
    m.note(0, 1.0, 1.0, 62, 0);
    let n = m.notes();
    assert_eq!(n.len(), 2);
    assert_eq!(
        n[0],
        Note {
            ch: 0,
            on: 0,
            off: 480,
            pitch: 61,
            vel: 127
        }
    );
    assert_eq!(
        n[1],
        Note {
            ch: 0,
            on: 480,
            off: 960,
            pitch: 62,
            vel: 1
        }
    );
}

#[test]
fn note_off_comes_before_note_on_at_the_same_tick() {
    let mut m = Midi::new(120.0);
    m.note(0, 0.0, 1.0, 60, 90);
    m.note(0, 1.0, 1.0, 62, 90);
    let b = m.to_bytes();
    // after the header (22 bytes) and the tempo (7): on 60 at 0, then at +480 off 60 before on 62
    assert_eq!(&b[29..33], [0x00, 0x90, 60, 90]);
    assert_eq!(&b[33..38], [0x83, 0x60, 0x80, 60, 0]);
    assert_eq!(&b[38..42], [0x00, 0x90, 62, 90]);
}

#[test]
fn harmony_helpers() {
    assert_eq!(chord(60, 9, "min", -1), [57, 60, 64]);
    assert_eq!(chord(62, 7, "7", 0), [69, 73, 76, 79]);
    assert_eq!(
        in_scale(60, "major", 60, 72),
        [60, 62, 64, 65, 67, 69, 71, 72]
    );
    assert_eq!(
        in_scale(62, "dorian", 62, 74),
        [62, 64, 65, 67, 69, 71, 72, 74]
    );
}

#[test]
fn every_mood_has_its_tempo() {
    let want = [
        ("playful", 112),
        ("curious", 96),
        ("sneaky", 104),
        ("suspense", 84),
        ("dramatic", 100),
        ("triumphant", 108),
        ("sad", 66),
        ("warm", 92),
        ("silence", 90),
        ("beat", 96),
        ("beat_warm", 90),
    ];
    assert_eq!(MOODS, want.map(|(m, _)| m));
    for (mood, bpm) in want {
        let mut m = Midi::new(100.0);
        assert_eq!(compose(mood, &mut m, 8, &mut Rng::new(1)), bpm, "{mood}");
        let notes = m.notes().len();
        if mood == "silence" {
            assert_eq!(notes, 0);
        } else {
            assert!(notes > 8, "{mood}: {notes}");
        }
    }
}

#[test]
fn melody_phrases_end_on_the_root() {
    let mut m = Midi::new(112.0);
    compose("playful", &mut m, 8, &mut Rng::new(5));
    let tune: Vec<Note> = m.notes().into_iter().filter(|n| n.ch == 1).collect();
    for bar in [3u32, 7] {
        let start = bar * 4 * 480;
        let in_bar: Vec<&Note> = tune
            .iter()
            .filter(|n| n.on >= start && n.on < start + 4 * 480)
            .collect();
        assert_eq!(in_bar.len(), 1, "bar {bar}: {in_bar:?}");
        let n = in_bar[0];
        assert_eq!(n.on, start);
        assert!((n.off - n.on).abs_diff(864) <= 1, "{n:?}"); // 3 beats × staccato 0.6
        assert_eq!(n.pitch % 12, 7, "{n:?}"); // key 60 + root 7
    }
}

#[test]
fn melody_stays_in_its_range() {
    for seed in 0..5 {
        let mut m = Midi::new(112.0);
        compose("playful", &mut m, 16, &mut Rng::new(seed));
        for n in m.notes().iter().filter(|n| n.ch == 1) {
            assert!((48..=67).contains(&n.pitch), "{n:?}");
        }
    }
}

#[test]
fn every_sting_writes_notes() {
    assert_eq!(STINGS, ["rimshot", "wahwah", "tada", "hit"]);
    for name in STINGS {
        let mut m = Midi::new(120.0);
        sting(&mut m, name);
        assert!(!m.notes().is_empty(), "{name}");
    }
    let mut m = Midi::new(120.0);
    sting(&mut m, "kazoo");
    assert!(m.notes().is_empty());
}

#[test]
fn same_seed_same_bytes() {
    let bytes = |seed| {
        let mut m = Midi::new(96.0);
        compose("curious", &mut m, 8, &mut Rng::new(seed));
        m.to_bytes()
    };
    assert_eq!(bytes(3), bytes(3));
    assert_ne!(bytes(3), bytes(4));
}
