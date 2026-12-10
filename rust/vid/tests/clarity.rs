use std::path::{Path, PathBuf};
use std::process::Command;
use vid::clarity::{Clarity, line, measure, problems};
use vidcore::ffmpeg::{encode_audio_f32, run};

const TAU: f32 = 2.0 * std::f32::consts::PI;

/// Sum of sines (frequency, amplitude), the same in every channel, written as 16-bit WAV.
fn write_tones(
    dir: &Path,
    name: &str,
    tones: &[(f32, f32)],
    rate: u32,
    channels: u16,
    seconds: f32,
) -> PathBuf {
    let n = (rate as f32 * seconds) as usize;
    let mut s = Vec::with_capacity(n * channels as usize);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let v: f32 = tones.iter().map(|&(f, a)| a * (TAU * f * t).sin()).sum();
        for _ in 0..channels {
            s.push(v);
        }
    }
    let p = dir.join(name);
    encode_audio_f32(&s, rate, channels, &p, &["-c:a", "pcm_s16le"]).unwrap();
    p
}

#[test]
fn speech_tone_is_all_speech() {
    let d = tempfile::tempdir().unwrap();
    let p = write_tones(d.path(), "tone.wav", &[(1000.0, 0.25)], 16_000, 1, 5.0);
    let c = measure(&p).unwrap();
    assert!(c.speech.unwrap() >= 99.0, "{c:?}");
    assert!(c.bass.unwrap() <= 0.1, "{c:?}");
    assert!((c.lufs.unwrap() + 15.0).abs() <= 0.2, "{c:?}");
    let pr = problems(&c);
    assert!(pr.is_empty(), "{pr:?}");
    assert!(line("tone.wav", &c, &pr).starts_with("CLEAR    "));
}

#[test]
fn bass_and_speech_split_evenly() {
    let d = tempfile::tempdir().unwrap();
    let p = write_tones(
        d.path(),
        "two.wav",
        &[(100.0, 0.2), (1000.0, 0.2)],
        16_000,
        1,
        5.0,
    );
    let c = measure(&p).unwrap();
    assert!((c.bass.unwrap() - 50.0).abs() <= 1.0, "{c:?}");
    assert!((c.speech.unwrap() - 50.0).abs() <= 1.0, "{c:?}");
    let pr = problems(&c);
    let not_loudness: Vec<&String> = pr.iter().filter(|p| !p.starts_with("loudness ")).collect();
    assert_eq!(not_loudness.len(), 1, "{pr:?}");
    assert!(not_loudness[0].starts_with("bass "), "{pr:?}");
}

#[test]
fn silence_is_unclear_not_a_pass() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("silent.wav");
    encode_audio_f32(&vec![0.0; 48_000], 16_000, 1, &p, &["-c:a", "pcm_s16le"]).unwrap();
    let c = measure(&p).unwrap();
    assert_eq!(c.speech, None);
    assert_eq!(c.bass, None);
    let pr = problems(&c);
    assert!(
        pr.iter().any(|x| x == "no loud part to measure (silent?)"),
        "{pr:?}"
    );
    assert!(line("silent.wav", &c, &pr).starts_with("UNCLEAR  "));
}

#[test]
fn numbers_ignore_channels_and_rate() {
    let d = tempfile::tempdir().unwrap();
    let mono = measure(&write_tones(
        d.path(),
        "m.wav",
        &[(1000.0, 0.25)],
        16_000,
        1,
        5.0,
    ))
    .unwrap();
    let stereo = measure(&write_tones(
        d.path(),
        "s.wav",
        &[(1000.0, 0.25)],
        48_000,
        2,
        5.0,
    ))
    .unwrap();
    assert!(
        (mono.speech.unwrap() - stereo.speech.unwrap()).abs() <= 0.2,
        "{mono:?} {stereo:?}"
    );
    assert!(
        (mono.bass.unwrap() - stereo.bass.unwrap()).abs() <= 0.2,
        "{mono:?} {stereo:?}"
    );
}

#[test]
fn line_format_matches_python() {
    let c = Clarity {
        speech: Some(47.3),
        bass: Some(2.1),
        lufs: Some(-14.0),
    };
    assert_eq!(
        line("v.mp4", &c, &[]),
        r#"CLEAR    v.mp4: {"speech": 47.3, "bass": 2.1, "lufs": -14.0}"#
    );
    let bad = Clarity {
        speech: Some(20.0),
        bass: Some(16.0),
        lufs: None,
    };
    assert_eq!(
        line("v.mp4", &bad, &problems(&bad)),
        "UNCLEAR  v.mp4: {\"speech\": 20.0, \"bass\": 16.0, \"lufs\": null}  \
        speech range 20.0% < 35.0% (muddy: VOICE_CLEAR missing?); bass 16.0% > 10.0% (boomy); \
        loudness unknown LUFS outside (-16.0, -12.0)"
    );
}

#[test]
fn cli_reports_each_file_and_fails_if_any_fails() {
    let d = tempfile::tempdir().unwrap();
    let good = write_tones(d.path(), "good.wav", &[(1000.0, 0.25)], 16_000, 1, 5.0);
    let missing = d.path().join("missing.wav");
    let silent = d.path().join("silent.wav");
    encode_audio_f32(
        &vec![0.0; 48_000],
        16_000,
        1,
        &silent,
        &["-c:a", "pcm_s16le"],
    )
    .unwrap();
    let noaudio = d.path().join("noaudio.mp4");
    run(&[
        "-f".as_ref(),
        "lavfi".as_ref(),
        "-i".as_ref(),
        "color=c=black:s=64x64:d=1".as_ref(),
        "-c:v".as_ref(),
        "mpeg4".as_ref(),
        noaudio.as_os_str(),
    ])
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("clarity")
        .args([&good, &missing, &silent, &noaudio])
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    assert!(
        lines[0].starts_with("CLEAR    ") && lines[0].contains("good.wav"),
        "{text}"
    );
    assert!(
        lines[1].starts_with("UNCLEAR  ") && lines[1].contains("missing.wav: could not read: "),
        "{text}"
    );
    assert!(
        lines[2].starts_with("UNCLEAR  ") && lines[2].contains("silent?"),
        "{text}"
    );
    assert!(
        lines[3].starts_with("UNCLEAR  ") && lines[3].contains("noaudio.mp4"),
        "{text}"
    );
    // the cause, not ffmpeg's generic last line
    assert!(
        lines[3].ends_with("could not read: Output file does not contain any stream"),
        "{text}"
    );
    assert!(
        lines[1].ends_with("could not read: Error opening input: No such file or directory"),
        "{text}"
    );
    assert_eq!(out.status.code(), Some(1));

    let ok = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("clarity")
        .arg(&good)
        .output()
        .unwrap();
    assert_eq!(
        ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok.stdout)
    );
}

#[test]
fn non_finite_samples_are_unclear_not_a_pass() {
    // 5 s of a clear 1 kHz tone with 10 ms of infinite samples: the shares become NaN, which must fail.
    let d = tempfile::tempdir().unwrap();
    let mut s: Vec<f32> = (0..80_000)
        .map(|i| 0.25 * (TAU * 1000.0 * i as f32 / 16_000.0).sin())
        .collect();
    for x in &mut s[16_000..16_160] {
        *x = f32::INFINITY;
    }
    let p = d.path().join("inf.wav");
    encode_audio_f32(&s, 16_000, 1, &p, &["-c:a", "pcm_f32le"]).unwrap();
    let c = measure(&p).unwrap();
    let found = problems(&c);
    assert!(!found.is_empty(), "{c:?} passed");
    assert!(found[0].contains("not numbers"), "{found:?}");
}
