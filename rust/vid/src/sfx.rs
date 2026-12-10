//! `vid sfx`: small sound effects made here, so there is nothing for a copyright claim to match (was
//! `doodle/sfx.py`). pop, stamp (a soft thump), whoosh (a picture arriving) and ding, placed on one mono
//! 44.1 kHz track as long as the video. Punchlines are left to `vid mix`.

use std::f64::consts::PI;
use vidcore::events::Event;
use vidcore::rng::Rng;

pub const SR: u32 = 44_100;
pub const SOUNDS: [&str; 4] = ["pop", "stamp", "whoosh", "ding"];

const SRF: f64 = SR as f64;

fn len(seconds: f64) -> usize {
    (seconds * SRF) as usize
}

fn pop() -> Vec<f32> {
    let n = len(0.07);
    let mut phase = 0.0;
    (0..n)
        .map(|i| {
            let f = 900.0 - 600.0 * i as f64 / n as f64; // pitch drops like a cork
            phase += 2.0 * PI * f / SRF;
            (0.55 * phase.sin() * (-(i as f64) / (0.018 * SRF)).exp()) as f32
        })
        .collect()
}

fn stamp() -> Vec<f32> {
    let mut rng = Rng::new(2);
    let n = len(0.16);
    let (mut phase, mut noise) = (0.0, 0.0);
    (0..n)
        .map(|i| {
            let i = i as f64;
            phase += 2.0 * PI * (110.0 - 50.0 * i / n as f64) / SRF;
            noise = 0.7 * noise + 0.3 * rng.uniform(-1.0, 1.0); // a dull slap on top of the thump
            (0.6 * phase.sin() * (-i / (0.05 * SRF)).exp()
                + 0.35 * noise * (-i / (0.012 * SRF)).exp()) as f32
        })
        .collect()
}

fn whoosh() -> Vec<f32> {
    let mut rng = Rng::new(3);
    let n = len(0.45);
    let (mut lo, mut hi) = (0.0, 0.0);
    (0..n)
        .map(|i| {
            let x = rng.uniform(-1.0, 1.0);
            let s = (PI * i as f64 / n as f64).sin();
            let k = 0.02 + 0.25 * s; // the band sweeps up and back down
            lo += k * (x - lo);
            hi += 0.5 * (lo - hi);
            (0.5 * (lo - hi) * s * s) as f32
        })
        .collect()
}

fn ding() -> Vec<f32> {
    (0..len(0.9))
        .map(|i| {
            let i = i as f64;
            let tone: f64 = [(1318.5, 0.35), (2637.0, 0.1), (3955.5, 0.04)]
                .iter()
                .map(|&(f, a)| a * (2.0 * PI * f * i / SRF).sin())
                .sum();
            ((-i / (0.25 * SRF)).exp() * tone) as f32
        })
        .collect()
}

/// The samples of one sound, or `None` for a kind that is not a sound.
pub fn sound(kind: &str) -> Option<Vec<f32>> {
    match kind {
        "pop" => Some(pop()),
        "stamp" => Some(stamp()),
        "whoosh" => Some(whoosh()),
        "ding" => Some(ding()),
        _ => None,
    }
}

/// One mono track, `seconds` long, with every sound event placed at its time. Events before 0 or at or
/// after the end are skipped; a sound that runs past the end is cut.
pub fn track(events: &[Event], seconds: f64) -> Vec<f32> {
    let mut out = vec![0.0f32; len(seconds.max(0.0))];
    let mut clips: [Option<Vec<f32>>; SOUNDS.len()] = Default::default();
    for e in events {
        if !(e.t >= 0.0 && e.t < seconds) {
            continue;
        }
        let Some(i) = SOUNDS.iter().position(|k| *k == e.kind) else {
            continue;
        };
        let clip: &[f32] = clips[i].get_or_insert_with(|| sound(SOUNDS[i]).unwrap_or_default());
        let start = len(e.t);
        for (o, v) in out.iter_mut().skip(start).zip(clip) {
            *o += v;
        }
    }
    out
}
