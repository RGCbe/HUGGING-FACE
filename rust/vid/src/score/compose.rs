//! The moods and stings, composed note by note: chords, bass, a melody made up fresh for every phrase,
//! drums. A copy of `score.py`'s composers; only the random numbers come from our own generator.

use super::midi::Midi;
use vidcore::rng::Rng;

pub const MOODS: [&str; 11] = [
    "playful",
    "curious",
    "sneaky",
    "suspense",
    "dramatic",
    "triumphant",
    "sad",
    "warm",
    "silence",
    "beat",
    "beat_warm",
];
pub const STINGS: [&str; 4] = ["rimshot", "wahwah", "tada", "hit"];

const DRUMS: u8 = 9;
const KICK: i32 = 36;
const SNARE: i32 = 38;
const HAT: i32 = 42;
const CRASH: i32 = 49;
const TRIANGLE: i32 = 81;
const WOOD_HI: i32 = 76;
const WOOD_LO: i32 = 77;
const SHAKER: i32 = 82;
const TOM_HI: i32 = 50;
const TOM_LO: i32 = 45;
const CLAP: i32 = 39;
const OPEN_HAT: i32 = 46;

/// (root, chord quality) per bar.
type Prog = [(i32, &'static str)];
/// (beat, length in beats) of each note in a bar.
type Rhythm = [(f64, f64)];

fn quality(q: &str) -> &'static [i32] {
    match q {
        "maj" => &[0, 4, 7],
        "min" => &[0, 3, 7],
        "dim" => &[0, 3, 6],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        _ => panic!("unknown chord quality {q}"),
    }
}

fn scale(s: &str) -> &'static [i32] {
    match s {
        "major" => &[0, 2, 4, 5, 7, 9, 11],
        "minor" => &[0, 2, 3, 5, 7, 8, 10],
        "dorian" => &[0, 2, 3, 5, 7, 9, 10],
        _ => panic!("unknown scale {s}"),
    }
}

pub fn chord(key: i32, root: i32, q: &str, octave: i32) -> Vec<i32> {
    quality(q)
        .iter()
        .map(|i| key + root + 12 * octave + i)
        .collect()
}

pub fn in_scale(key: i32, s: &str, lo: i32, hi: i32) -> Vec<i32> {
    let s = scale(s);
    (lo..=hi)
        .filter(|p| s.contains(&(p - key).rem_euclid(12)))
        .collect()
}

/// A tune: one rhythm motif per four-bar phrase, notes walking between chord tones, each phrase ending on
/// the chord's root.
#[allow(clippy::too_many_arguments)]
fn melody(
    m: &mut Midi,
    ch: u8,
    rng: &mut Rng,
    key: i32,
    s: &str,
    prog: &Prog,
    bars: usize,
    (lo, hi): (i32, i32),
    vel: i32,
    rhythms: &[&Rhythm],
    staccato: f64,
) {
    let notes = in_scale(key, s, lo, hi);
    let mut pitch = notes[notes.len() / 2];
    for phrase in (0..bars).step_by(4) {
        let motif = rhythms[rng.below(rhythms.len())];
        for b in phrase..(phrase + 4).min(bars) {
            let (root, q) = prog[b % prog.len()];
            let pcs: Vec<i32> = quality(q).iter().map(|i| i % 12).collect();
            let tones: Vec<i32> = notes
                .iter()
                .copied()
                .filter(|p| pcs.contains(&(p - key - root).rem_euclid(12)))
                .collect();
            let last_bar = b % 4 == 3;
            let this: &Rhythm = if last_bar { &[(0.0, 3.0)] } else { motif };
            for (k, &(beat, dur)) in this.iter().enumerate() {
                let target = if last_bar {
                    tones
                        .iter()
                        .copied()
                        .filter(|p| (p - key - root).rem_euclid(12) == 0)
                        .min_by_key(|p| (p - pitch).abs())
                        .unwrap_or(pitch)
                } else {
                    let pool = if k == 0 || rng.random() < 0.6 {
                        &tones
                    } else {
                        &notes
                    };
                    let mut near = pool.clone();
                    near.sort_by_key(|p| (p - pitch).abs());
                    near.truncate(4);
                    if near.is_empty() {
                        pitch
                    } else {
                        near[rng.below(near.len())]
                    }
                };
                pitch = target;
                let v = vel + rng.range_i64(-8, 8) as i32;
                m.note(ch, 4.0 * b as f64 + beat, dur * staccato, pitch, v);
            }
        }
    }
}

fn programs(m: &mut Midi, list: &[(u8, u8, u8)]) {
    for &(ch, p, v) in list {
        m.program(ch, p, v);
    }
}

fn playful(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 60;
    let prog: &Prog = &[
        (0, "maj"),
        (9, "min"),
        (5, "maj"),
        (7, "maj"),
        (0, "maj"),
        (9, "min"),
        (2, "min"),
        (7, "7"),
    ];
    programs(m, &[(0, 45, 100), (1, 70, 110), (2, 12, 80)]); // pizzicato, bassoon, marimba
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 8];
        let c = chord(key, root, q, -1);
        m.note(0, t, 0.4, c[0] - 12, 90);
        m.note(0, t + 2.0, 0.4, c[2] - 12, 80);
        for off in [0.5, 1.5, 2.5, 3.5] {
            for &p in &chord(key, root, q, 1)[..3] {
                m.note(2, t + off, 0.2, p, 45);
            }
        }
        m.note(DRUMS, t, 0.1, WOOD_LO, 55);
        m.note(DRUMS, t + 2.0, 0.1, WOOD_HI, 50);
    }
    melody(
        m,
        1,
        rng,
        key,
        "major",
        prog,
        bars,
        (48, 67),
        78,
        &[
            &[
                (0.0, 0.5),
                (0.5, 0.5),
                (1.0, 0.5),
                (2.0, 0.5),
                (2.5, 0.5),
                (3.0, 1.0),
            ],
            &[(0.0, 1.0), (1.0, 0.5), (1.5, 0.5), (2.0, 1.0), (3.0, 0.5)],
            &[
                (0.0, 0.5),
                (1.0, 0.5),
                (1.5, 0.5),
                (2.0, 0.5),
                (3.0, 0.5),
                (3.5, 0.5),
            ],
        ],
        0.6,
    );
    112
}

fn curious(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 62;
    let prog: &Prog = &[(0, "min"), (10, "maj"), (5, "maj"), (0, "min")];
    programs(m, &[(0, 45, 90), (1, 73, 95), (2, 8, 85)]); // pizzicato, flute, celesta
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        let c = chord(key, root, q, 0);
        m.note(0, t, 1.5, c[0] - 24, 75);
        m.note(0, t + 2.0, 1.5, c[2] - 24, 65);
        let arp = [c[0], c[1], c[2], c[0] + 12, c[1] + 12];
        for (i, &a) in [0, 1, 2, 3, 4, 3, 2, 1].iter().enumerate() {
            m.note(2, t + i as f64 * 0.5, 0.45, arp[a] + 12, 42);
        }
        if b % 2 == 0 {
            m.note(DRUMS, t, 0.5, TRIANGLE, 38);
        }
    }
    melody(
        m,
        1,
        rng,
        key,
        "dorian",
        prog,
        bars,
        (69, 86),
        62,
        &[
            &[(0.0, 2.0), (2.0, 1.0), (3.0, 1.0)],
            &[(0.0, 1.0), (1.0, 3.0)],
            &[(0.0, 1.5), (1.5, 0.5), (2.0, 2.0)],
        ],
        1.0,
    );
    96
}

fn sneaky(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 52;
    let prog: &Prog = &[(0, "min"), (0, "min"), (5, "min"), (7, "7")];
    programs(m, &[(0, 45, 105), (1, 71, 100)]); // pizzicato, clarinet
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, _) = prog[b % 4];
        let nxt = prog[(b + 1) % 4].0;
        // tiptoe, with a creep up
        let walk = [
            key + root - 12,
            key + root - 5,
            key + root - 12,
            key + nxt - 13,
        ];
        for (i, &p) in walk.iter().enumerate() {
            m.note(0, t + i as f64, 0.35, p, if i % 2 == 0 { 88 } else { 72 });
        }
        m.note(DRUMS, t + 1.0, 0.1, HAT, 45);
        m.note(DRUMS, t + 3.0, 0.1, HAT, 50);
    }
    melody(
        m,
        1,
        rng,
        key,
        "minor",
        prog,
        bars,
        (64, 79),
        70,
        &[
            &[(0.5, 0.5), (1.0, 0.5), (2.5, 0.5), (3.0, 0.5)],
            &[(0.0, 0.5), (0.5, 0.5), (2.0, 0.5), (3.5, 0.5)],
        ],
        0.5,
    );
    104
}

fn suspense(m: &mut Midi, bars: usize, _rng: &mut Rng) -> u32 {
    let key = 57;
    let prog: &Prog = &[(0, "min"), (0, "min"), (-4, "maj"), (-5, "maj")];
    // tremolo strings, contrabass, piano, timpani
    programs(m, &[(0, 44, 95), (1, 43, 110), (2, 0, 70), (3, 47, 100)]);
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        let c = chord(key, root, q, -1);
        for p in [c[0], c[2]] {
            m.note(0, t, 4.0, p, 58);
        }
        for beat in [0.0, 0.75] {
            m.note(1, t + beat, 0.4, c[0] - 12, 92); // a heartbeat
        }
        m.note(3, t, 0.6, c[0] - 12, 75);
        let tick = [key + root + 24, key + root + 25];
        for i in 0..8 {
            m.note(
                2,
                t + i as f64 * 0.5,
                0.15,
                tick[i % 2],
                30 + (b % 4) as i32 * 4,
            );
        }
    }
    84
}

fn dramatic(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 62;
    let prog: &Prog = &[(0, "min"), (-4, "maj"), (5, "min"), (7, "maj")];
    // strings, horn, timpani, taiko
    programs(m, &[(0, 48, 100), (1, 60, 110), (2, 47, 110), (3, 116, 90)]);
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        for p in chord(key, root, q, -1) {
            m.note(0, t, 4.0, p, 72);
        }
        m.note(2, t, 0.8, key + root - 24, 100);
        m.note(2, t + 2.0, 0.8, key + root - 24, 85);
        for (i, accent) in [1, 0, 0, 1, 0, 0, 1, 0].iter().enumerate() {
            m.note(
                3,
                t + i as f64 * 0.5,
                0.3,
                45,
                if *accent == 1 { 90 } else { 55 },
            );
        }
        if b % 4 == 0 {
            m.note(DRUMS, t, 1.0, CRASH, 75);
        }
        if b % 4 == 3 {
            for i in 0..8 {
                // a timpani roll into the next phrase
                m.note(
                    2,
                    t + 2.0 + i as f64 * 0.25,
                    0.25,
                    key + root - 24,
                    60 + i * 6,
                );
            }
        }
    }
    melody(
        m,
        1,
        rng,
        key,
        "minor",
        prog,
        bars,
        (55, 72),
        92,
        &[
            &[(0.0, 2.0), (2.0, 1.0), (3.0, 1.0)],
            &[(0.0, 1.5), (1.5, 0.5), (2.0, 2.0)],
            &[(0.0, 3.0), (3.0, 1.0)],
        ],
        1.0,
    );
    100
}

fn triumphant(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 60;
    let prog: &Prog = &[(0, "maj"), (5, "maj"), (7, "maj"), (0, "maj")];
    programs(m, &[(0, 48, 95), (1, 61, 115), (2, 47, 105)]); // strings, brass, timpani
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        for p in chord(key, root, q, -1) {
            m.note(0, t, 4.0, p, 70);
        }
        m.note(2, t, 0.8, key + root - 24, 95);
        // a march
        for (beat, v) in [
            (0.0, 75),
            (1.0, 60),
            (1.5, 55),
            (2.0, 70),
            (3.0, 60),
            (3.25, 50),
            (3.5, 58),
        ] {
            m.note(DRUMS, t + beat, 0.1, SNARE, v);
        }
        if b % 4 == 0 {
            m.note(DRUMS, t, 1.0, CRASH, 80);
        }
    }
    melody(
        m,
        1,
        rng,
        key,
        "major",
        prog,
        bars,
        (60, 79),
        98,
        &[
            &[(0.0, 1.5), (1.5, 0.5), (2.0, 2.0)],
            &[(0.0, 0.75), (0.75, 0.25), (1.0, 1.0), (2.0, 2.0)],
            &[(0.0, 1.0), (1.0, 1.0), (2.0, 1.0), (3.0, 1.0)],
        ],
        1.0,
    );
    108
}

fn sad(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 57;
    let prog: &Prog = &[(0, "min"), (-4, "maj"), (3, "maj"), (-2, "maj")];
    programs(m, &[(0, 0, 90), (1, 42, 105), (2, 49, 70)]); // piano, cello, slow strings
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        let c = chord(key, root, q, -1);
        let arp = [
            c[0] - 12,
            c[2] - 12,
            c[1],
            c[2],
            c[0] + 12,
            c[2],
            c[1],
            c[2] - 12,
        ];
        for (i, &p) in arp.iter().enumerate() {
            m.note(0, t + i as f64 * 0.5, 0.9, p, 50);
        }
        for p in chord(key, root, q, 0) {
            m.note(2, t, 4.0, p, 38);
        }
    }
    melody(
        m,
        1,
        rng,
        key,
        "minor",
        prog,
        bars,
        (48, 64),
        72,
        &[
            &[(0.0, 2.0), (2.0, 2.0)],
            &[(0.0, 3.0), (3.0, 1.0)],
            &[(0.0, 1.0), (1.0, 3.0)],
        ],
        1.0,
    );
    66
}

fn warm(m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let key = 55;
    let prog: &Prog = &[(0, "maj"), (9, "min"), (5, "maj"), (7, "maj")];
    programs(m, &[(0, 24, 100), (1, 73, 90), (2, 49, 60)]); // nylon guitar, flute, slow strings
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        let c = chord(key, root, q, 0);
        let pick = [
            c[0] - 12,
            c[2] - 12,
            c[1],
            c[2],
            c[0] + 12,
            c[2],
            c[1],
            c[2] - 12,
        ];
        for (i, &p) in pick.iter().enumerate() {
            m.note(
                0,
                t + i as f64 * 0.5,
                1.0,
                p,
                if i % 4 == 0 { 58 } else { 46 },
            );
        }
        for &p in &c {
            m.note(2, t, 4.0, p + 12, 32);
        }
        for i in 0..8 {
            m.note(
                DRUMS,
                t + i as f64 * 0.5,
                0.1,
                SHAKER,
                if i % 2 == 1 { 28 } else { 36 },
            );
        }
    }
    melody(
        m,
        1,
        rng,
        key,
        "major",
        prog,
        bars,
        (67, 84),
        60,
        &[
            &[(0.0, 1.0), (1.0, 1.0), (2.0, 2.0)],
            &[(0.0, 2.0), (2.0, 1.0), (3.0, 1.0)],
            &[(1.0, 1.0), (2.0, 1.0), (3.0, 1.0)],
        ],
        1.0,
    );
    92
}

/// A steady bed for a Short: drums, bass and a quiet pad, no tune (the voice is the tune).
fn beat(m: &mut Midi, bars: usize, _rng: &mut Rng) -> u32 {
    let key = 50;
    let prog: &Prog = &[(0, "min"), (-4, "maj"), (5, "min"), (7, "maj")];
    programs(m, &[(0, 38, 100), (1, 89, 70)]); // synth bass, warm pad
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        for p in chord(key, root, q, 0) {
            m.note(1, t, 4.0, p, 34);
        }
        for (at, d, v) in [
            (0.0, 0.9, 92),
            (1.75, 0.25, 70),
            (2.0, 0.9, 86),
            (3.5, 0.4, 72),
        ] {
            m.note(0, t + at, d, key + root - 24, v);
        }
        for (at, v) in [(0.0, 96), (1.75, 70), (2.0, 92)] {
            m.note(DRUMS, t + at, 0.1, KICK, v);
        }
        for at in [1.0, 3.0] {
            m.note(DRUMS, t + at, 0.1, CLAP, 72);
        }
        for i in 0..8 {
            m.note(
                DRUMS,
                t + i as f64 * 0.5,
                0.1,
                HAT,
                if i % 2 == 1 { 46 } else { 58 },
            );
        }
        if b % 4 == 3 {
            // a small hi-hat run into the next phrase
            for i in 0..4 {
                m.note(DRUMS, t + 3.0 + i as f64 * 0.25, 0.1, HAT, 40 + i * 6);
            }
            m.note(DRUMS, t + 3.5, 0.4, OPEN_HAT, 50);
        }
        if b % 8 == 0 {
            m.note(DRUMS, t, 1.0, CRASH, 50);
        }
    }
    96
}

/// The softer bed for a warm or sad stretch of a Short: no clap on every beat, a shaker, a warm pad.
fn beat_warm(m: &mut Midi, bars: usize, _rng: &mut Rng) -> u32 {
    let key = 55;
    let prog: &Prog = &[(0, "maj"), (9, "min"), (5, "maj"), (7, "maj")];
    programs(m, &[(0, 33, 95), (1, 89, 75)]); // electric bass, warm pad
    for b in 0..bars {
        let t = 4.0 * b as f64;
        let (root, q) = prog[b % 4];
        for p in chord(key, root, q, 0) {
            m.note(1, t, 4.0, p, 36);
        }
        for (at, d, v) in [(0.0, 1.4, 80), (2.5, 1.2, 66)] {
            m.note(0, t + at, d, key + root - 24, v);
        }
        for (at, v) in [(0.0, 78), (2.5, 62)] {
            m.note(DRUMS, t + at, 0.1, KICK, v);
        }
        m.note(DRUMS, t + 3.0, 0.1, CLAP, 50);
        for i in 0..8 {
            m.note(
                DRUMS,
                t + i as f64 * 0.5,
                0.1,
                SHAKER,
                if i % 2 == 1 { 30 } else { 40 },
            );
        }
    }
    90
}

fn silence(m: &mut Midi, _bars: usize, _rng: &mut Rng) -> u32 {
    m.program(0, 0, 100);
    90
}

/// Composes `bars` bars of `mood` into `m` and returns the mood's tempo (bpm). The mood must be one of
/// `MOODS`; `vid score` checks the names before anything is composed.
pub fn compose(mood: &str, m: &mut Midi, bars: usize, rng: &mut Rng) -> u32 {
    let f = match mood {
        "playful" => playful,
        "curious" => curious,
        "sneaky" => sneaky,
        "suspense" => suspense,
        "dramatic" => dramatic,
        "triumphant" => triumphant,
        "sad" => sad,
        "warm" => warm,
        "silence" => silence,
        "beat" => beat,
        "beat_warm" => beat_warm,
        _ => panic!("unknown mood {mood}"),
    };
    f(m, bars, rng)
}

/// A musical hit for a punchline. An unknown name writes nothing.
pub fn sting(m: &mut Midi, name: &str) {
    match name {
        "rimshot" => {
            // ba-dum-tss
            for (beat, notes) in [
                (0.0, &[TOM_HI, KICK][..]),
                (0.35, &[TOM_LO][..]),
                (0.8, &[CRASH, KICK, SNARE][..]),
            ] {
                for &p in notes {
                    m.note(DRUMS, beat, 0.3, p, 110);
                }
            }
        }
        "wahwah" => {
            // the sad trombone
            m.program(0, 57, 120);
            for (i, p) in [55, 54, 53].into_iter().enumerate() {
                m.note(0, i as f64 * 0.6, 0.55, p, 100);
            }
            m.note(0, 1.8, 2.0, 52, 100);
        }
        "tada" => {
            m.program(0, 61, 120);
            for p in [60, 64, 67, 72] {
                m.note(0, 0.0, 0.25, p, 105);
                m.note(0, 0.33, 1.6, p, 115);
            }
            m.note(DRUMS, 0.33, 1.0, CRASH, 100);
        }
        "hit" => {
            m.program(0, 55, 120);
            m.program(1, 47, 120);
            for p in [50, 57, 62] {
                m.note(0, 0.0, 1.0, p, 115);
            }
            m.note(1, 0.0, 1.0, 38, 120);
            m.note(DRUMS, 0.0, 1.0, CRASH, 110);
        }
        _ => {}
    }
}
