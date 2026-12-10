use std::path::{Path, PathBuf};
use vidcore::ffmpeg::{decode_audio_f32, encode_audio_f32, probe_duration, run};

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
