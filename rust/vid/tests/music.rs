use std::process::Command;
use vid::music::{MusicOptions, render_music};

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

#[test]
fn length_is_exact() {
    assert_eq!(render_music(10.0, &MusicOptions::default()).len(), 882_000);
}

#[test]
fn peak_is_point_eight() {
    let m = render_music(10.0, &MusicOptions::default());
    let peak = m.iter().fold(0f32, |p, x| p.max(x.abs()));
    assert!((peak - 0.8).abs() < 1e-6, "{peak}");
}

#[test]
fn same_seed_same_audio_other_seed_differs() {
    let o = MusicOptions::default();
    assert_eq!(
        o,
        MusicOptions {
            bpm: 104.0,
            seed: 1
        }
    );
    let a = render_music(6.0, &o);
    assert_eq!(a, render_music(6.0, &o));
    assert_ne!(
        a,
        render_music(
            6.0,
            &MusicOptions {
                seed: 2,
                ..o.clone()
            }
        )
    );
}

#[test]
fn short_piece_does_not_panic() {
    let m = render_music(2.0, &MusicOptions::default());
    assert_eq!(m.len(), 176_400);
    assert_eq!((m[0], m[1]), (0.0, 0.0));
    assert!(m[m.len() - 2].abs() < 1e-3 && m[m.len() - 1].abs() < 1e-3);
    assert!(render_music(0.5, &MusicOptions::default()).len() == 44_100);
    assert!(render_music(0.0, &MusicOptions::default()).is_empty());
}

#[test]
fn fades_in_and_out() {
    let m = render_music(10.0, &MusicOptions::default());
    let s = |a: f64, b: f64| &m[(a * 44_100.0) as usize * 2..(b * 44_100.0) as usize * 2];
    let middle = rms(s(4.0, 5.0));
    assert!(
        rms(s(0.0, 0.1)) < middle / 4.0,
        "{} {middle}",
        rms(s(0.0, 0.1))
    );
    assert!(
        rms(s(9.9, 10.0)) < middle / 4.0,
        "{} {middle}",
        rms(s(9.9, 10.0))
    );
}

#[test]
fn cli_writes_16bit_stereo() {
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("out.wav");
    let o = Command::new(env!("CARGO_BIN_EXE_vid"))
        .arg("music")
        .arg(&out)
        .arg("10")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!("wrote {}: 10.0s at 104 bpm\n", out.display())
    );
    let b = std::fs::read(&out).unwrap();
    assert_eq!(u16::from_le_bytes([b[22], b[23]]), 2);
    assert_eq!(u32::from_le_bytes(b[24..28].try_into().unwrap()), 44_100);
    assert_eq!(
        u32::from_le_bytes(b[40..44].try_into().unwrap()),
        10 * 44_100 * 4
    );
}

#[test]
fn cli_rejects_a_tempo_that_is_not_above_zero() {
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("out.wav");
    for bpm in ["-5", "0"] {
        let o = Command::new(env!("CARGO_BIN_EXE_vid"))
            .arg("music")
            .arg(&out)
            .args(["3", "--bpm", bpm])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(1), "{bpm}");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("--bpm must be above 0"),
            "{bpm}"
        );
        assert!(!out.exists());
    }
}
