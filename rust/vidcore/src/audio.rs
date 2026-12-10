//! The owner's voice made clear on phone speakers, shared by every video builder (was `doodle/voicefx.py`).
//!
//! Measured on 21 Nov 2026: our ElevenLabs voice had 62–70% of its energy at 150–500 Hz (boom a phone cannot
//! play) and only 17–20% at 500–2,000 Hz, where speech is understood. The owner heard these settings ("B")
//! and chose them.

macro_rules! voice_clear {
    () => {
        "highpass=f=170,lowshelf=f=350:g=-9,equalizer=f=1200:t=q:w=1.2:g=7,\
equalizer=f=2800:t=q:w=1.2:g=2,acompressor=threshold=-22dB:ratio=3:attack=5:release=90:makeup=6"
    };
}

/// ffmpeg filters: bass below 170 Hz off, the 150–350 Hz boom down 9 dB, the 1.2 kHz speech range up 7 dB, a
/// little 2.8 kHz bite, and a gentle compressor so every word is equally loud.
pub const VOICE_CLEAR: &str = voice_clear!();

/// `VOICE_CLEAR` with a gentle noise reduction before it and a soft gate after it, so the room hiss in the
/// pauses drops away (the mix's voice chain).
pub const VOICE_POLISH: &str = concat!(
    "afftdn=nr=10:nf=-50:tn=1,",
    voice_clear!(),
    ",agate=threshold=0.02:ratio=3:attack=5:release=150:range=0.1"
);

/// A pause inside a voice piece longer than `LONG_PAUSE` seconds becomes `KEEP_PAUSE` seconds.
pub const KEEP_PAUSE: f64 = 0.22;
pub const LONG_PAUSE: f64 = 0.32;

/// `a` (mono) with every quiet stretch longer than `longer` seconds cut to `keep` seconds. The silence at the
/// very start and end is left alone. Quiet means a 10 ms window whose RMS is under 3% of the loudest window's,
/// or under 0.002.
pub fn shorten_pauses(a: &[f32], sr: u32, keep: f64, longer: f64) -> Vec<f32> {
    let w = (0.01 * sr as f64) as usize;
    if w == 0 || a.len() < 3 * w {
        return a.to_vec();
    }
    let levels: Vec<f64> = a
        .chunks_exact(w)
        .map(|c| (c.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / w as f64).sqrt())
        .collect();
    let loudest = levels.iter().cloned().fold(0.0, f64::max);
    let quiet: Vec<bool> = levels
        .iter()
        .map(|&l| l < (loudest * 0.03).max(0.002))
        .collect();
    let n = quiet.len();
    let keep_len = (keep * sr as f64) as usize;
    let mut out = Vec::with_capacity(a.len());
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j < n && quiet[j] == quiet[i] {
            j += 1;
        }
        let end = if j < n { j * w } else { a.len() };
        let mut piece = &a[i * w..end];
        if quiet[i] && i > 0 && j < n && (j - i) as f64 * 0.01 > longer {
            piece = &piece[..keep_len.min(piece.len())];
        }
        out.extend_from_slice(piece);
        i = j;
    }
    out
}
