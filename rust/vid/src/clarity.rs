//! `vid clarity`: is the voice in a finished video clear on a phone speaker? (was `doodle/clarity.py`)
//!
//! Over the loud parts (where the voice is) it measures the share of energy in the speech range
//! (500–2,000 Hz, at least 35%), the share of bass a phone cannot play (below 150 Hz, at most 10%), and the
//! integrated loudness (between -16 and -12 LUFS).

use rustfft::FftPlanner;
use rustfft::num_complex::Complex;
use std::path::Path;
use vidcore::ffmpeg::{FfmpegError, decode_audio_f32, integrated_lufs};

pub const SR: u32 = 16000;
pub const MIN_SPEECH: f64 = 35.0;
pub const MAX_BASS: f64 = 10.0;
pub const LUFS_RANGE: (f64, f64) = (-16.0, -12.0);

/// Frame length of the spectrum.
const N: usize = 2048;
/// A frame counts as loud when its plain RMS is above this.
const LOUD_RMS: f64 = 0.01;

/// The three numbers; `speech` and `bass` are `None` when nothing was loud enough to measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clarity {
    pub speech: Option<f64>,
    pub bass: Option<f64>,
    pub lufs: Option<f64>,
}

/// Measures one file (any audio or video ffmpeg reads).
pub fn measure(path: &Path) -> Result<Clarity, FfmpegError> {
    let a = decode_audio_f32(path, SR, 1)?;
    let (speech, bass) = match mean_power(&a) {
        Some(p) => (Some(band(&p, 500.0, 2000.0)), Some(band(&p, 0.0, 150.0))),
        None => (None, None),
    };
    Ok(Clarity {
        speech,
        bass,
        lufs: integrated_lufs(path)?,
    })
}

/// Mean |rfft|² of the Hann-windowed loud frames (half-overlapping, as `range(0, len - n, n // 2)`).
fn mean_power(a: &[f32]) -> Option<Vec<f64>> {
    let fft = FftPlanner::<f64>::new().plan_fft_forward(N);
    // numpy.hanning: symmetric
    let window: Vec<f64> = (0..N)
        .map(|k| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * k as f64 / (N - 1) as f64).cos())
        .collect();
    let mut sum = vec![0.0; N / 2 + 1];
    let mut frames = 0usize;
    let mut buf = vec![Complex::new(0.0, 0.0); N];
    let mut start = 0;
    while start + N < a.len() {
        let frame = &a[start..start + N];
        let rms = (frame.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / N as f64).sqrt();
        if rms > LOUD_RMS {
            for ((b, &x), w) in buf.iter_mut().zip(frame).zip(&window) {
                *b = Complex::new(x as f64 * w, 0.0);
            }
            fft.process(&mut buf);
            for (s, b) in sum.iter_mut().zip(&buf) {
                *s += b.norm_sqr();
            }
            frames += 1;
        }
        start += N / 2;
    }
    (frames > 0).then(|| sum.iter().map(|s| s / frames as f64).collect())
}

/// Share (percent, 1 decimal) of the power at lo ≤ f < hi.
fn band(power: &[f64], lo: f64, hi: f64) -> f64 {
    let total: f64 = power.iter().sum();
    let part: f64 = power
        .iter()
        .enumerate()
        .filter(|(k, _)| {
            let f = *k as f64 * SR as f64 / N as f64;
            lo <= f && f < hi
        })
        .map(|(_, p)| p)
        .sum();
    (1000.0 * part / total).round() / 10.0
}

/// What fails, in `clarity.py`'s order (speech, bass, loudness); empty when the file is clear.
pub fn problems(c: &Clarity) -> Vec<String> {
    let mut out = Vec::new();
    // NaN (from infinite samples) would pass both comparisons below, so it is caught first.
    let broken = c.speech.is_some_and(f64::is_nan) || c.bass.is_some_and(f64::is_nan);
    match c.speech {
        None => out.push("no loud part to measure (silent?)".to_string()),
        Some(_) if broken => out.push(
            "speech and bass unknown: the audio holds samples that are not numbers (inf or NaN)"
                .to_string(),
        ),
        Some(s) if s < MIN_SPEECH => out.push(format!(
            "speech range {s:.1}% < {MIN_SPEECH:.1}% (muddy: VOICE_CLEAR missing?)"
        )),
        Some(_) => {}
    }
    if let Some(b) = c.bass.filter(|&b| !broken && b > MAX_BASS) {
        out.push(format!("bass {b:.1}% > {MAX_BASS:.1}% (boomy)"));
    }
    let (lo, hi) = LUFS_RANGE;
    if !c.lufs.is_some_and(|l| (lo..=hi).contains(&l)) {
        let l = c.lufs.map_or("unknown".to_string(), |l| format!("{l:.1}"));
        out.push(format!("loudness {l} LUFS outside ({lo:.1}, {hi:.1})"));
    }
    out
}

/// One report line, laid out as `clarity.py` printed it.
pub fn line(path: &str, c: &Clarity, problems: &[String]) -> String {
    let num = |v: Option<f64>| v.map_or("null".to_string(), |x| format!("{x:.1}"));
    let status = if problems.is_empty() {
        "CLEAR  "
    } else {
        "UNCLEAR"
    };
    let mut s = format!(
        "{status}  {path}: {{\"speech\": {}, \"bass\": {}, \"lufs\": {}}}",
        num(c.speech),
        num(c.bass),
        num(c.lufs)
    );
    if !problems.is_empty() {
        s.push_str("  ");
        s.push_str(&problems.join("; "));
    }
    s
}

/// The line for a file that could not be measured: the first thing ffmpeg complained about (the cause; its
/// last lines are generic), without its `[component @ 0x...]` tag.
pub fn unreadable_line(path: &str, e: &FfmpegError) -> String {
    let why = match e {
        FfmpegError::Failed { stderr_tail, .. } => {
            let first = stderr_tail
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("ffmpeg failed");
            match (first.starts_with('['), first.find("] ")) {
                (true, Some(end)) => first[end + 2..].to_string(),
                _ => first.to_string(),
            }
        }
        other => other.to_string().replace('\n', " "),
    };
    format!("UNCLEAR  {path}: could not read: {why}")
}

/// Checks every file, prints one line each, and says whether all were clear.
pub fn run(files: &[impl AsRef<Path>]) -> bool {
    let mut all_clear = true;
    for f in files {
        let path = f.as_ref().display().to_string();
        let text = match measure(f.as_ref()) {
            Ok(c) => {
                let p = problems(&c);
                all_clear &= p.is_empty();
                line(&path, &c, &p)
            }
            Err(e) => {
                all_clear = false;
                unreadable_line(&path, &e)
            }
        };
        println!("{text}");
    }
    all_clear
}
