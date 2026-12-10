//! `vid score`: original background music that follows the story's moods, like a film score (was
//! `doodle/score.py`).
//!
//! The render events' mood cues split the video into stretches. Each stretch gets its own piece in that
//! mood, composed note by note (`compose`), written as MIDI (`midi`), played on the FluidR3 General MIDI
//! sound font, levelled, and cross-faded into the next. Sting events go to a separate track that
//! `vid mix` lays over the voice without ducking. Without mood cues the whole video is "playful".

pub mod compose;
pub mod midi;

use compose::{MOODS, STINGS, compose, sting};
use midi::Midi;
use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vidcore::events::Event;
use vidcore::rng::Rng;

pub const SR: u32 = 44_100;
const SRF: f64 = SR as f64;
/// Seconds each side of a mood change.
const FADE: f64 = 1.2;
/// A mood that would last less than this is folded into the one before.
const SHORTEST: f64 = 3.0;
pub const DEFAULT_SF2: &str = "/usr/share/sounds/sf2/FluidR3_GM.sf2";

#[derive(Debug, Clone, PartialEq)]
pub struct Stretch {
    pub t0: f64,
    pub t1: f64,
    pub mood: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreOptions {
    pub seed: u64,
    pub sf2: PathBuf,
}

impl Default for ScoreOptions {
    fn default() -> ScoreOptions {
        ScoreOptions {
            seed: 1,
            sf2: DEFAULT_SF2.into(),
        }
    }
}

/// Interleaved stereo at 44.1 kHz; `stings` only when there were sting events.
#[derive(Debug, Clone)]
pub struct Score {
    pub music: Vec<f32>,
    pub stings: Option<Vec<f32>>,
    pub log: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ScoreError {
    #[error("unknown moods or stings: {0}; use {moods} and {stings}", moods = MOODS.join(", "), stings = STINGS.join(", "))]
    UnknownNames(String),
    #[error("sound font not found: {} (install fluid-soundfont-gm)", .0.display())]
    NoSoundFont(PathBuf),
    #[error("could not read the sound font {path}: {msg}")]
    SoundFont { path: String, msg: String },
    #[error("could not play the score: {0}")]
    Play(String),
}

/// Every mood and sting named in the events must be one we can play.
pub fn check_names(events: &[Event]) -> Result<(), ScoreError> {
    let mut unknown: Vec<String> = events
        .iter()
        .filter_map(|e| match e.kind.as_str() {
            "mood" => Some((e.mood.as_deref(), &MOODS[..])),
            "sting" => Some((e.name.as_deref(), &STINGS[..])),
            _ => None,
        })
        .filter(|(name, known)| !name.is_some_and(|n| known.contains(&n)))
        .map(|(name, _)| name.unwrap_or("(no name)").to_string())
        .collect();
    unknown.sort();
    unknown.dedup();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(ScoreError::UnknownNames(unknown.join(", ")))
    }
}

/// The mood stretches: each change of mood, with a too-short mood folded into the one before.
pub fn stretches(events: &[Event], seconds: f64) -> Vec<Stretch> {
    let mut cues: Vec<(f64, String)> = events
        .iter()
        .filter(|e| e.kind == "mood")
        .map(|e| (e.t, e.mood.clone().unwrap_or_default()))
        .collect();
    if cues.first().is_none_or(|c| c.0 > 0.01) {
        let first = cues.first().map_or("playful".to_string(), |c| c.1.clone());
        cues.insert(0, (0.0, first));
    }
    let mut out: Vec<Stretch> = Vec::new();
    for (i, (t, mood)) in cues.iter().enumerate() {
        let end = cues.get(i + 1).map_or(seconds, |c| c.0);
        match out.last_mut() {
            Some(last) if end - t < SHORTEST || last.mood == *mood => last.t1 = end,
            _ => out.push(Stretch {
                t0: *t,
                t1: end,
                mood: mood.clone(),
            }),
        }
    }
    out
}

/// Scales interleaved stereo so that its loud frames (either channel above 0.001) have this RMS.
pub fn level(stereo: &mut [f32], rms_db: f64) {
    let (mut sum, mut count) = (0.0f64, 0usize);
    for f in stereo.chunks_exact(2) {
        if f[0].abs().max(f[1].abs()) > 1e-3 {
            sum += (f[0] as f64).powi(2) + (f[1] as f64).powi(2);
            count += 2;
        }
    }
    if count == 0 {
        return;
    }
    let rms = (sum / count as f64).sqrt();
    let gain = (10f64.powf(rms_db / 20.0) / rms.max(1e-9)) as f32;
    for x in stereo {
        *x *= gain;
    }
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0f32, |p, v| p.max(v.abs()))
}

fn load_font(path: &Path) -> Result<Arc<SoundFont>, ScoreError> {
    let file = std::fs::File::open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ScoreError::NoSoundFont(path.to_path_buf())
        } else {
            ScoreError::SoundFont {
                path: path.display().to_string(),
                msg: e.to_string(),
            }
        }
    })?;
    let font = SoundFont::new(&mut BufReader::new(file)).map_err(|e| ScoreError::SoundFont {
        path: path.display().to_string(),
        msg: format!("{e:?}"),
    })?;
    Ok(Arc::new(font))
}

/// Plays `m` on the sound font for exactly `frames` frames (reverb and chorus on, as in fluidsynth).
fn play(font: &Arc<SoundFont>, m: &Midi, frames: usize) -> Result<Vec<f32>, ScoreError> {
    let synth = Synthesizer::new(font, &SynthesizerSettings::new(SR as i32))
        .map_err(|e| ScoreError::Play(format!("{e:?}")))?;
    let file = MidiFile::new(&mut Cursor::new(m.to_bytes()))
        .map_err(|e| ScoreError::Play(format!("{e:?}")))?;
    let mut seq = MidiFileSequencer::new(synth);
    seq.play(&Arc::new(file), false);
    let (mut left, mut right) = (vec![0f32; frames], vec![0f32; frames]);
    seq.render(&mut left, &mut right);
    Ok(left
        .iter()
        .zip(&right)
        .flat_map(|(&l, &r)| [l, r])
        .collect())
}

/// numpy's `linspace(0, π/2, n)[k]`.
fn quarter(n: usize, k: usize) -> f64 {
    if n <= 1 {
        0.0
    } else {
        std::f64::consts::FRAC_PI_2 * k as f64 / (n - 1) as f64
    }
}

/// The score: the music track (`seconds` + 1 s long) and, if there are sting events, the stings track.
pub fn render_score(seconds: f64, events: &[Event], o: &ScoreOptions) -> Result<Score, ScoreError> {
    check_names(events)?;
    let font = load_font(&o.sf2)?;
    let seconds = seconds.max(0.0);
    let n = ((seconds + 1.0) * SRF) as usize;
    let mut music = vec![0f32; n * 2];
    let mut log = Vec::new();
    for (k, s) in stretches(events, seconds).iter().enumerate() {
        let start = (s.t0 - FADE).max(0.0);
        let stop = (seconds + 1.0).min(s.t1 + FADE);
        // the tempo, found by composing one bar
        let bpm = compose(&s.mood, &mut Midi::new(100.0), 1, &mut Rng::new(0));
        let bars = ((stop - start) / (240.0 / bpm as f64)).ceil().max(0.0) as usize + 1;
        let len = ((stop - start).max(0.0) * SRF) as usize;
        let mut piece = if s.mood == "silence" {
            vec![0f32; len * 2]
        } else {
            let mut m = Midi::new(bpm as f64);
            let seed = o.seed.wrapping_mul(100).wrapping_add(k as u64);
            compose(&s.mood, &mut m, bars, &mut Rng::new(seed));
            let mut p = play(&font, &m, len)?;
            level(&mut p, -20.0);
            p
        };
        // equal-power fades across each mood change
        if s.t0 > 0.0 {
            let f = len.min(if s.t0 >= FADE {
                (2.0 * FADE * SRF) as usize
            } else {
                (s.t0 * 2.0 * SRF) as usize
            });
            for j in 0..f {
                let g = quarter(f, j).sin() as f32;
                piece[2 * j] *= g;
                piece[2 * j + 1] *= g;
            }
        }
        if s.t1 < seconds {
            let f = len.min((2.0 * FADE * SRF) as usize);
            for j in 0..f {
                let g = quarter(f, j).cos() as f32;
                let at = len - f + j;
                piece[2 * at] *= g;
                piece[2 * at + 1] *= g;
            }
        }
        let i = (start * SRF) as usize;
        if i < n {
            for (dst, src) in music[2 * i..].iter_mut().zip(&piece) {
                *dst += src;
            }
        }
        log.push(format!(
            "  {:6.1}-{:6.1}s {} at {} bpm",
            s.t0, s.t1, s.mood, bpm
        ));
    }
    let scale = 1.0f32.max(peak(&music) / 0.9);
    for x in &mut music {
        *x /= scale;
    }

    let hits: Vec<&Event> = events.iter().filter(|e| e.kind == "sting").collect();
    let stings = if hits.is_empty() {
        None
    } else {
        let mut track = vec![0f32; n * 2];
        for e in hits {
            let i = (e.t * SRF) as usize;
            if !(e.t >= 0.0 && i < n) {
                continue; // outside the track
            }
            let mut m = Midi::new(120.0);
            sting(&mut m, e.name.as_deref().unwrap_or_default());
            let frames = ((m.end_seconds() + 1.0) * SRF) as usize;
            let mut s = play(&font, &m, frames)?;
            level(&mut s, -18.0);
            let scale = 1.0f32.max(peak(&s) / 0.9); // each sting as loud as the others, without clipping
            for (dst, src) in track[2 * i..].iter_mut().zip(&s) {
                *dst += src / scale;
            }
        }
        for x in &mut track {
            *x = x.clamp(-0.95, 0.95);
        }
        Some(track)
    };
    Ok(Score { music, stings, log })
}
