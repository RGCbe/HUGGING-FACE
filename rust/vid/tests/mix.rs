use std::path::{Path, PathBuf};
use std::process::Command;
use vid::mix::{MixOptions, graph, mix, music_filter};
use vidcore::ffmpeg::{encode_audio_f32, integrated_lufs, probe_duration};

const TAU: f32 = 2.0 * std::f32::consts::PI;

#[test]
fn graph_matches_python_default() {
    assert_eq!(
        graph(&MixOptions::default(), &[], false),
        "[0:a]aformat=sample_rates=44100:channel_layouts=stereo,afftdn=nr=10:nf=-50:tn=1,highpass=f=170,\
lowshelf=f=350:g=-9,equalizer=f=1200:t=q:w=1.2:g=7,equalizer=f=2800:t=q:w=1.2:g=2,\
acompressor=threshold=-22dB:ratio=3:attack=5:release=90:makeup=6,agate=threshold=0.02:ratio=3:attack=5:release=150:range=0.1,\
loudnorm=I=-16:TP=-2:LRA=11,aformat=sample_rates=44100,asplit=2[v][key];\
[1:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.3[m];\
[m][key]sidechaincompress=threshold=0.03:ratio=3:attack=30:release=900[duck];\
[v][duck]amix=inputs=2:duration=first:normalize=0,loudnorm=I=-14:TP=-1.5:LRA=11[out]"
    );
}

#[test]
fn music_filter_with_two_punches() {
    assert_eq!(
        music_filter(0.3, &[5.0, 12.25]),
        "volume=0.3,volume='1-clip(max(min((t-4.100)/0.12,(5.500-t)/0.12),min((t-11.350)/0.12,(12.750-t)/0.12)),0,1)':eval=frame"
    );
    assert_eq!(music_filter(0.3, &[]), "volume=0.3");
}

#[test]
fn graph_numbers_sfx_and_sting_inputs() {
    let o = MixOptions {
        stings: Some("st.wav".into()),
        ..MixOptions::default()
    };
    let g = graph(&o, &[], true);
    assert!(
        g.contains("[2:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.5[fx];"),
        "{g}"
    );
    assert!(
        g.contains("[3:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.35[st];"),
        "{g}"
    );
    assert!(
        g.contains("[v][duck][fx][st]amix=inputs=4:duration=first:normalize=0,"),
        "{g}"
    );
    // stings without effects take input 2
    let g = graph(&o, &[], false);
    assert!(
        g.contains("[2:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.35[st];"),
        "{g}"
    );
    assert!(g.contains("[v][duck][st]amix=inputs=3:"), "{g}");
}

#[test]
fn plain_voice_skips_polish() {
    let g = graph(
        &MixOptions {
            plain_voice: true,
            ..MixOptions::default()
        },
        &[],
        false,
    );
    assert!(!g.contains("afftdn") && !g.contains("agate"), "{g}");
    assert!(
        g.starts_with(
            "[0:a]aformat=sample_rates=44100:channel_layouts=stereo,loudnorm=I=-16:TP=-2:LRA=11,"
        ),
        "{g}"
    );
}

/// 4 s mono 24 kHz voice-like bursts (300 Hz + 1.2 kHz, half a second on, a quarter off) and
/// 10 s of a stereo 48 kHz chord.
fn fixtures(dir: &Path) -> (PathBuf, PathBuf) {
    let voice: Vec<f32> = (0..96_000)
        .map(|i| {
            let t = i as f32 / 24_000.0;
            let on = (t % 0.75) < 0.5;
            if on {
                0.3 * (TAU * 300.0 * t).sin() + 0.2 * (TAU * 1200.0 * t).sin()
            } else {
                0.0
            }
        })
        .collect();
    let v = dir.join("voice.wav");
    encode_audio_f32(&voice, 24_000, 1, &v, &["-c:a", "pcm_s16le"]).unwrap();
    let music: Vec<f32> = (0..480_000)
        .flat_map(|i| {
            let t = i as f32 / 48_000.0;
            let x = [261.6, 329.6, 392.0]
                .iter()
                .map(|f| 0.15 * (TAU * f * t).sin())
                .sum::<f32>();
            [x, x]
        })
        .collect();
    let m = dir.join("music.wav");
    encode_audio_f32(&music, 48_000, 2, &m, &["-c:a", "pcm_s16le"]).unwrap();
    (v, m)
}

#[test]
fn mix_output_is_as_long_as_the_voice() {
    let d = tempfile::tempdir().unwrap();
    let (v, m) = fixtures(d.path());
    let out = d.path().join("out.m4a");
    mix(&v, &m, &out, &MixOptions::default()).unwrap();
    let len = probe_duration(&out).unwrap();
    assert!((len - 4.0).abs() <= 0.1, "{len}");
    let lufs = integrated_lufs(&out).unwrap().unwrap();
    assert!((lufs + 14.0).abs() <= 1.5, "{lufs}");
}

#[test]
fn mix_adds_sound_effects() {
    let d = tempfile::tempdir().unwrap();
    let (v, m) = fixtures(d.path());
    let ev = d.path().join("ev.json");
    std::fs::write(&ev, r#"[{"t":1,"kind":"pop"},{"t":2,"kind":"punch"}]"#).unwrap();
    let out = d.path().join("out.m4a");
    mix(
        &v,
        &m,
        &out,
        &MixOptions {
            events: Some(ev),
            ..MixOptions::default()
        },
    )
    .unwrap();
    let len = probe_duration(&out).unwrap();
    assert!((len - 4.0).abs() <= 0.1, "{len}");
}

#[test]
fn cli_accepts_negative_lufs() {
    let d = tempfile::tempdir().unwrap();
    let (v, m) = fixtures(d.path());
    let out = d.path().join("o.m4a");
    let o = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("mix")
        .args([&v, &m, &out])
        .args(["--lufs", "-16", "--music-gain", "0.25"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!("wrote {}\n", out.display())
    );
    assert!(out.exists());
}

#[test]
fn punch_in_the_first_second_silences_the_music_from_the_start() {
    // A punchline at 0.3 s: the pause would start before 0 (t--0.600), so the music is silent from the start
    // and back by 0.3 + PUNCH_AFTER (0.5) s.
    let d = tempfile::tempdir().unwrap();
    let tone: Vec<f32> = (0..88_200)
        .map(|i| 0.5 * (TAU * 440.0 * i as f32 / 44_100.0).sin())
        .collect();
    let m = d.path().join("tone.wav");
    encode_audio_f32(&tone, 44_100, 1, &m, &["-c:a", "pcm_f32le"]).unwrap();
    let out = d.path().join("ducked.wav");
    let filter = music_filter(1.0, &[0.3]);
    vidcore::ffmpeg::run(&[
        "-i".as_ref(),
        m.as_os_str(),
        "-af".as_ref(),
        filter.as_ref(),
        "-c:a".as_ref(),
        "pcm_f32le".as_ref(),
        out.as_os_str(),
    ])
    .unwrap();
    let a = vidcore::ffmpeg::decode_audio_f32(&out, 44_100, 1).unwrap();
    let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    let at = |s: f64| (s * 44_100.0) as usize;
    assert!(rms(&a[..at(0.6)]) < 1e-3, "{}", rms(&a[..at(0.6)]));
    assert!(
        rms(&a[at(1.0)..at(1.9)]) > 0.3,
        "{}",
        rms(&a[at(1.0)..at(1.9)])
    );

    // and a whole mix with that punchline works
    let (v, mu) = fixtures(d.path());
    let ev = d.path().join("ev.json");
    std::fs::write(&ev, r#"[{"t":0.3,"kind":"punch"}]"#).unwrap();
    let out = d.path().join("out.m4a");
    let o = MixOptions {
        events: Some(ev),
        ..MixOptions::default()
    };
    mix(&v, &mu, &out, &o).unwrap();
    let len = probe_duration(&out).unwrap();
    assert!((len - 4.0).abs() <= 0.1, "{len}");
}

#[test]
fn mix_takes_a_stereo_48k_voice() {
    let d = tempfile::tempdir().unwrap();
    let (v, m) = fixtures(d.path());
    let mono = vidcore::ffmpeg::decode_audio_f32(&v, 48_000, 1).unwrap();
    let stereo: Vec<f32> = mono.iter().flat_map(|&x| [x, x]).collect();
    let v48 = d.path().join("voice48.wav");
    encode_audio_f32(&stereo, 48_000, 2, &v48, &["-c:a", "pcm_s16le"]).unwrap();
    let out = d.path().join("out.m4a");
    mix(&v48, &m, &out, &MixOptions::default()).unwrap();
    let len = probe_duration(&out).unwrap();
    assert!((len - 4.0).abs() <= 0.1, "{len}");
}

#[test]
fn mix_reports_an_input_without_audio() {
    let d = tempfile::tempdir().unwrap();
    let (v, m) = fixtures(d.path());
    let video = d.path().join("noaudio.mkv");
    vidcore::ffmpeg::run(&[
        "-f".as_ref(),
        "lavfi".as_ref(),
        "-i".as_ref(),
        "color=c=black:s=64x64:d=1".as_ref(),
        "-c:v".as_ref(),
        "ffv1".as_ref(),
        video.as_os_str(),
    ])
    .unwrap();
    let out = d.path().join("out.m4a");
    assert!(mix(&video, &m, &out, &MixOptions::default()).is_err());
    assert!(mix(&v, &video, &out, &MixOptions::default()).is_err());
}
