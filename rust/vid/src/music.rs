//! `vid music`: original background music for doodle videos, a light, playful explainer loop (was
//! `doodle/music.py`).
//!
//! Plucked bass, marimba arpeggios, a whistled tune that comes and goes, and soft ticks, over an eight-bar
//! progression. Everything is made here, so there is no third-party audio and nothing for a copyright claim
//! to match. The same seed always makes the same piece.

use std::f64::consts::PI;
use vidcore::rng::Rng;

pub const SR: u32 = 44_100;
const SRF: f64 = SR as f64;

#[derive(Debug, Clone, PartialEq)]
pub struct MusicOptions {
    pub bpm: f64,
    pub seed: u64,
}

impl Default for MusicOptions {
    fn default() -> MusicOptions {
        MusicOptions {
            bpm: 104.0,
            seed: 1,
        }
    }
}

/// C major: C - Am - F - G | C - Am - Dm - G (bass root, chord tones as MIDI notes).
const PROGRESSION: [(i32, [i32; 3]); 8] = [
    (48, [60, 64, 67]),
    (45, [57, 60, 64]),
    (41, [53, 57, 60]),
    (43, [55, 59, 62]),
    (48, [60, 64, 67]),
    (45, [57, 60, 64]),
    (50, [62, 65, 69]),
    (43, [55, 59, 62]),
];

/// The whistled tune for every other eight-bar phrase: (bar, beat offset, MIDI note, beats).
const TUNE: [(usize, f64, i32, f64); 21] = [
    (0, 0.0, 76, 1.0),
    (0, 1.0, 79, 1.0),
    (0, 2.0, 76, 2.0),
    (1, 0.0, 72, 1.5),
    (1, 1.5, 74, 0.5),
    (1, 2.0, 76, 2.0),
    (2, 0.0, 77, 1.0),
    (2, 1.0, 76, 1.0),
    (2, 2.0, 74, 2.0),
    (3, 0.0, 71, 2.0),
    (3, 2.0, 74, 2.0),
    (4, 0.0, 76, 1.0),
    (4, 1.0, 79, 1.0),
    (4, 2.0, 84, 2.0),
    (5, 0.0, 81, 1.0),
    (5, 1.0, 79, 1.0),
    (5, 2.0, 76, 2.0),
    (6, 0.0, 77, 1.5),
    (6, 1.5, 76, 0.5),
    (6, 2.0, 74, 2.0),
    (7, 0.0, 79, 3.0),
];

fn hz(midi: i32) -> f64 {
    440.0 * 2f64.powf((midi - 69) as f64 / 12.0)
}

/// Sample times 0, 1/SR, ... for `dur` seconds.
fn times(dur: f64) -> impl Iterator<Item = f64> {
    (0..(dur * SRF) as usize).map(|k| k as f64 / SRF)
}

/// numpy's `linspace(start, stop, n)[k]`.
fn linspace(start: f64, stop: f64, n: usize, k: usize) -> f64 {
    if n <= 1 {
        start
    } else {
        start + (stop - start) * k as f64 / (n - 1) as f64
    }
}

/// Karplus-Strong plucked string: a short noise burst through a damped delay line.
fn pluck(rng: &mut Rng, f: f64, dur: f64) -> Vec<f64> {
    let n = (dur * SRF) as usize;
    let period = ((SRF / f) as usize).max(1);
    let mut buf: Vec<f64> = (0..period).map(|_| rng.uniform(-1.0, 1.0)).collect();
    (0..n)
        .map(|i| {
            let (j, next) = (i % period, (i + 1) % period);
            let out = buf[j];
            buf[j] = 0.996 * 0.5 * (buf[j] + buf[next]);
            out * linspace(1.0, 0.0, n, i).sqrt()
        })
        .collect()
}

fn marimba(f: f64, dur: f64) -> Vec<f64> {
    times(dur)
        .map(|t| {
            let tone = (2.0 * PI * f * t).sin() * (-t * 7.0).exp()
                + 0.35 * (2.0 * PI * f * 4.0 * t).sin() * (-t * 22.0).exp()
                + 0.12 * (2.0 * PI * f * 9.9 * t).sin() * (-t * 45.0).exp();
            tone * (t / 0.002).min(1.0)
        })
        .collect()
}

fn whistle(f: f64, dur: f64) -> Vec<f64> {
    let mut sum = 0.0;
    times(dur)
        .map(|t| {
            sum += 1.0 + 0.006 * (2.0 * PI * 5.5 * t).sin() * (t / 0.15).min(1.0); // vibrato, cumulative
            let env = (t / 0.04).min(1.0) * ((dur - t) / 0.08).min(1.0);
            (2.0 * PI * f * sum / SRF).sin() * env
        })
        .collect()
}

fn tick(rng: &mut Rng) -> Vec<f64> {
    let n = (0.04 * SRF) as usize;
    let u: Vec<f64> = (0..=n).map(|_| rng.uniform(-1.0, 1.0)).collect();
    // the difference of neighbours: a crude high-pass
    (0..n)
        .map(|k| (u[k + 1] - u[k]) * (-(k as f64 / SRF) * 120.0).exp())
        .collect()
}

fn kick() -> Vec<f64> {
    times(0.18)
        .map(|t| (2.0 * PI * (55.0 + 90.0 * (-t * 30.0).exp()) * t).sin() * (-t * 18.0).exp())
        .collect()
}

struct Track {
    l: Vec<f64>,
    r: Vec<f64>,
}

impl Track {
    /// Adds `sig` at `t` seconds, at `gain`, panned (-1 left, 1 right) with equal power.
    fn add(&mut self, sig: &[f64], t: f64, gain: f64, pan: f64) {
        let i = (t * SRF) as usize;
        if i >= self.l.len() {
            return;
        }
        let (gl, gr) = ((0.5 * (1.0 - pan)).sqrt(), (0.5 * (1.0 + pan)).sqrt());
        for (k, s) in sig.iter().take(self.l.len() - i).enumerate() {
            self.l[i + k] += s * gain * gl;
            self.r[i + k] += s * gain * gr;
        }
    }
}

/// The piece as interleaved stereo at 44.1 kHz, exactly `seconds` long, faded in and out, peak 0.8.
pub fn render_music(seconds: f64, o: &MusicOptions) -> Vec<f32> {
    let seconds = seconds.max(0.0);
    let mut rng = Rng::new(o.seed);
    let beat = 60.0 / o.bpm;
    let bar = 4.0 * beat;
    let total = ((seconds + 2.0) * SRF) as usize;
    let mut tr = Track {
        l: vec![0.0; total],
        r: vec![0.0; total],
    };
    let n_bars = (seconds / bar).ceil() as usize;
    for b in 0..n_bars {
        let t_bar = b as f64 * bar;
        let (root, chord) = PROGRESSION[b % 8];
        let phrase = b / 8;
        let p = pluck(&mut rng, hz(root), 0.9);
        tr.add(&p, t_bar, 0.55, 0.0);
        let p = pluck(&mut rng, hz(root + 7), 0.6);
        tr.add(&p, t_bar + 2.0 * beat, 0.45, 0.0);
        let p = pluck(&mut rng, hz(root + 12), 0.4);
        tr.add(&p, t_bar + 3.5 * beat, 0.3, 0.0);
        tr.add(&kick(), t_bar, 0.35, 0.0);
        // marimba eighth notes, going up then (on odd phrases) up-and-down
        let [c0, c1, c2] = chord;
        let pattern = if phrase % 2 == 1 {
            [c0, c1, c2, c0 + 12, c2, c1, c0, c1]
        } else {
            [c0, c1, c2, c0 + 12, c0, c1, c2, c2 + 12]
        };
        for (k, note) in pattern.iter().enumerate() {
            let pan = if k % 2 == 1 { 0.35 } else { -0.35 };
            tr.add(
                &marimba(hz(note + 12), 0.5),
                t_bar + k as f64 * beat / 2.0,
                0.22,
                pan,
            );
        }
        for k in 0..4 {
            let t = tick(&mut rng);
            tr.add(&t, t_bar + k as f64 * beat + beat / 2.0, 0.08, 0.5);
        }
        if phrase % 2 == 1 {
            for &(_, off, note, beats) in TUNE.iter().filter(|x| x.0 == b % 8) {
                let w = whistle(hz(note), beats * beat * 0.95);
                tr.add(&w, t_bar + off * beat, 0.16, -0.1);
            }
        }
    }

    // Crop, fade in and out (each clamped to the length), normalise to a modest level: the mix ducks it
    // further under the voice.
    let n = (seconds * SRF) as usize;
    let fi = ((1.5 * SRF) as usize).min(n);
    let fo = ((3.0 * SRF) as usize).min(n);
    let fade = |k: usize| {
        let fin = if k < fi {
            linspace(0.0, 1.0, fi, k)
        } else {
            1.0
        };
        let fout = if k + fo >= n {
            linspace(1.0, 0.0, fo, k + fo - n)
        } else {
            1.0
        };
        fin * fout
    };
    let mut out: Vec<f64> = (0..n)
        .flat_map(|k| [tr.l[k] * fade(k), tr.r[k] * fade(k)])
        .collect();
    let peak = out.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    for x in &mut out {
        *x = *x / (peak + 1e-9) * 0.8;
    }
    out.into_iter().map(|x| x as f32).collect()
}
