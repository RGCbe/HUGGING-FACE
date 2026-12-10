//! `vid mix`: background music under a voiceover, ducking the music whenever the voice speaks (was
//! `doodle/mix.py`).
//!
//! The voice is first cleaned up for phone speakers (`VOICE_POLISH`; `plain_voice` skips it), then brought to
//! -16 LUFS, so `music_gain` means the same whatever level the voice was recorded at. The music dips a little
//! under speech (a gentle, slow sidechain compression keyed on the voice). The result is stereo,
//! loudness-normalised, and as long as the voice. With render events, the sound effects are added at
//! `sfx_gain`, and at each punchline the music stops from a moment before it until just after, so the joke
//! lands in silence. Stings (from `vid score`) are added at `sting_gain` after the ducking.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use vidcore::audio::VOICE_POLISH;
use vidcore::events::{EventsError, read_events};
use vidcore::ffmpeg::{FfmpegError, probe_duration, run};

/// Seconds of silence before and after a punchline, and the fade into and out of it.
const PUNCH_BEFORE: f64 = 0.9;
const PUNCH_AFTER: f64 = 0.5;
const RAMP: f64 = 0.12;

#[derive(Debug, Clone, PartialEq)]
pub struct MixOptions {
    pub music_gain: f64,
    pub lufs: f64,
    pub events: Option<PathBuf>,
    pub sfx_gain: f64,
    pub stings: Option<PathBuf>,
    pub sting_gain: f64,
    pub plain_voice: bool,
}

impl Default for MixOptions {
    fn default() -> MixOptions {
        MixOptions {
            music_gain: 0.30,
            lufs: -14.0,
            events: None,
            sfx_gain: 0.5,
            stings: None,
            sting_gain: 0.35,
            plain_voice: false,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MixError {
    #[error(transparent)]
    Ffmpeg(#[from] FfmpegError),
    #[error(transparent)]
    Events(#[from] EventsError),
    #[error("could not write the effects track: {0}")]
    Io(#[from] std::io::Error),
}

/// The music's volume, with a pause at each punchline: 1 minus how far into a pause `t` is, each pause
/// ramping down and back up over `RAMP` seconds.
pub fn music_filter(gain: f64, punches: &[f64]) -> String {
    let mut music = format!("volume={gain}");
    let mut deepest: Option<String> = None;
    for p in punches {
        let gap = format!(
            "min((t-{:.3})/{RAMP},({:.3}-t)/{RAMP})",
            p - PUNCH_BEFORE,
            p + PUNCH_AFTER
        );
        deepest = Some(match deepest {
            None => gap,
            Some(d) => format!("max({d},{gap})"),
        });
    }
    if let Some(d) = deepest {
        music += &format!(",volume='1-clip({d},0,1)':eval=frame");
    }
    music
}

/// The ffmpeg filter graph, in `mix.py`'s order. Inputs: voice 0, music 1, then the effects track if
/// `with_sfx`, then the stings if `o.stings` is set.
pub fn graph(o: &MixOptions, punches: &[f64], with_sfx: bool) -> String {
    const STEREO: &str = "aformat=sample_rates=44100:channel_layouts=stereo";
    let polish = if o.plain_voice {
        String::new()
    } else {
        format!("{VOICE_POLISH},")
    };
    let mut g = format!(
        "[0:a]{STEREO},{polish}loudnorm=I=-16:TP=-2:LRA=11,aformat=sample_rates=44100,asplit=2[v][key];\
[1:a]{STEREO},{music}[m];\
[m][key]sidechaincompress=threshold=0.03:ratio=3:attack=30:release=900[duck];",
        music = music_filter(o.music_gain, punches)
    );
    let mut layers = vec!["[v]", "[duck]"];
    let mut next = 2;
    if with_sfx {
        g += &format!("[{next}:a]{STEREO},volume={}[fx];", o.sfx_gain);
        layers.push("[fx]");
        next += 1;
    }
    if o.stings.is_some() {
        g += &format!("[{next}:a]{STEREO},volume={}[st];", o.sting_gain);
        layers.push("[st]");
    }
    g += &format!(
        "{}amix=inputs={}:duration=first:normalize=0,loudnorm=I={}:TP=-1.5:LRA=11[out]",
        layers.concat(),
        layers.len(),
        o.lufs
    );
    g
}

/// Mixes `voice` and `music` into `out` (AAC 192k, 44.1 kHz stereo).
pub fn mix(voice: &Path, music: &Path, out: &Path, o: &MixOptions) -> Result<(), MixError> {
    let events = match &o.events {
        Some(p) => read_events(p)?,
        None => Vec::new(),
    };
    let punches: Vec<f64> = events
        .iter()
        .filter(|e| e.kind == "punch")
        .map(|e| e.t)
        .collect();
    let tmp = tempfile::tempdir()?;
    let effects = tmp.path().join("sfx.wav");
    let with_sfx = events
        .iter()
        .any(|e| crate::sfx::SOUNDS.contains(&e.kind.as_str()));
    if with_sfx {
        let seconds = probe_duration(voice)?;
        let track = crate::sfx::track(&events, seconds);
        vidcore::wav::write_wav_i16(&effects, crate::sfx::SR, 1, &track)?;
    }
    let g = graph(o, &punches, with_sfx);
    let mut args: Vec<&OsStr> = vec![
        "-i".as_ref(),
        voice.as_os_str(),
        "-i".as_ref(),
        music.as_os_str(),
    ];
    if with_sfx {
        args.extend([OsStr::new("-i"), effects.as_os_str()]);
    }
    if let Some(s) = &o.stings {
        args.extend([OsStr::new("-i"), s.as_os_str()]);
    }
    args.extend(
        [
            "-filter_complex",
            &g,
            "-map",
            "[out]",
            "-ar",
            "44100",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
        ]
        .map(OsStr::new),
    );
    args.push(out.as_os_str());
    run(&args)?;
    Ok(())
}
