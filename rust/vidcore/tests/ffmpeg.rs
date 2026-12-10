use std::path::{Path, PathBuf};
use vidcore::ffmpeg::{decode_audio_f32, encode_audio_f32, integrated_lufs, probe_duration, run};

/// A one-second 440 Hz sine at 48 kHz, made with ffmpeg's lavfi source (amplitude 1/8).
fn sine(dir: &Path) -> PathBuf {
    let p = dir.join("sine.wav");
    run(&[
        "-f".as_ref(),
        "lavfi".as_ref(),
        "-i".as_ref(),
        "sine=frequency=440:sample_rate=48000:duration=1".as_ref(),
        p.as_os_str(),
    ])
    .unwrap();
    p
}

#[test]
fn probe_duration_of_one_second() {
    let d = tempfile::tempdir().unwrap();
    assert!((probe_duration(&sine(d.path())).unwrap() - 1.0).abs() < 0.01);
}

#[test]
fn decode_mono_48k() {
    let d = tempfile::tempdir().unwrap();
    let s = decode_audio_f32(&sine(d.path()), 48_000, 1).unwrap();
    assert!((s.len() as i64 - 48_000).abs() <= 1, "{}", s.len());
    let rms = (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    assert!((rms - 0.125 / 2f32.sqrt()).abs() < 0.002, "{rms}");
}

#[test]
fn decode_stereo_doubles_length() {
    let d = tempfile::tempdir().unwrap();
    let s = decode_audio_f32(&sine(d.path()), 48_000, 2).unwrap();
    assert!((s.len() as i64 - 96_000).abs() <= 2, "{}", s.len());
}

#[test]
fn encode_then_decode_round_trip() {
    let d = tempfile::tempdir().unwrap();
    let s = decode_audio_f32(&sine(d.path()), 48_000, 1).unwrap();
    let out = d.path().join("out.wav");
    encode_audio_f32(&s, 48_000, 1, &out, &["-c:a", "pcm_f32le"]).unwrap();
    let back = decode_audio_f32(&out, 48_000, 1).unwrap();
    assert_eq!(back.len(), s.len());
    let max = s
        .iter()
        .zip(&back)
        .map(|(a, b)| (a - b).abs())
        .fold(0f32, f32::max);
    assert!(max < 1e-6, "{max}");
}

#[test]
fn missing_input_names_the_file() {
    let e = decode_audio_f32(Path::new("/nope/x.wav"), 48_000, 1).unwrap_err();
    assert!(e.to_string().contains("/nope/x.wav"), "{e}");
}

/// A 1 kHz sine of amplitude `amp`, mono, written as 16-bit WAV.
fn tone(dir: &Path, name: &str, amp: f32, rate: u32, seconds: f32) -> PathBuf {
    let n = (rate as f32 * seconds) as usize;
    let s: Vec<f32> = (0..n)
        .map(|i| amp * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / rate as f32).sin())
        .collect();
    let p = dir.join(name);
    encode_audio_f32(&s, rate, 1, &p, &["-c:a", "pcm_s16le"]).unwrap();
    p
}

#[test]
fn integrated_lufs_of_known_tones() {
    // Hand-worked: a sine's loudness is -3.01 + 20·log10(amp) LUFS (K-weighting is ~0 dB at 1 kHz).
    // Checked with ffmpeg 6.1.1 on 10 Dec 2026: -9.0 and -15.0.
    let d = tempfile::tempdir().unwrap();
    let loud = integrated_lufs(&tone(d.path(), "a.wav", 0.5, 48_000, 5.0))
        .unwrap()
        .unwrap();
    assert!((loud + 9.0).abs() <= 0.2, "{loud}");
    let soft = integrated_lufs(&tone(d.path(), "b.wav", 0.25, 48_000, 5.0))
        .unwrap()
        .unwrap();
    assert!((soft + 15.0).abs() <= 0.2, "{soft}");
}

#[test]
fn integrated_lufs_errors_on_missing_file() {
    let d = tempfile::tempdir().unwrap();
    assert!(integrated_lufs(&d.path().join("missing.wav")).is_err());
}
