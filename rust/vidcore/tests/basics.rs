use vidcore::events::read_events;
use vidcore::rng::Rng;
use vidcore::wav::{write_wav_i16, write_wav_pcm16_bytes};

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes(b[i..i + 2].try_into().unwrap())
}

#[test]
fn wav_header_is_pcm16() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.wav");
    write_wav_i16(&p, 44_100, 2, &[1.5, -1.5, 0.5, 0.0, 0.25, -0.25]).unwrap();
    let b = std::fs::read(&p).unwrap();
    assert_eq!(b.len(), 44 + 12);
    assert_eq!(&b[0..4], b"RIFF");
    assert_eq!(u32_at(&b, 4), 48);
    assert_eq!(&b[8..16], b"WAVEfmt ");
    assert_eq!(u32_at(&b, 16), 16);
    assert_eq!(u16_at(&b, 20), 1);
    assert_eq!(u16_at(&b, 22), 2);
    assert_eq!(u32_at(&b, 24), 44_100);
    assert_eq!(u32_at(&b, 28), 176_400);
    assert_eq!(u16_at(&b, 32), 4);
    assert_eq!(u16_at(&b, 34), 16);
    assert_eq!(&b[36..40], b"data");
    assert_eq!(u32_at(&b, 40), 12);
    let s: Vec<i16> = b[44..]
        .chunks(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();
    assert_eq!(s, [32767, -32767, 16384, 0, 8192, -8192]);
}

#[test]
fn pcm_bytes_get_the_same_header() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("v.wav");
    write_wav_pcm16_bytes(&p, 24_000, 1, &[1, 2, 3, 4]).unwrap();
    let b = std::fs::read(&p).unwrap();
    assert_eq!(b.len(), 48);
    assert_eq!(u32_at(&b, 24), 24_000);
    assert_eq!(u32_at(&b, 28), 48_000);
    assert_eq!(u16_at(&b, 32), 2);
    assert_eq!(u32_at(&b, 40), 4);
    assert_eq!(&b[44..], [1, 2, 3, 4]);
}

#[test]
fn no_part_file_left() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.wav");
    write_wav_i16(&p, 44_100, 1, &[0.1; 10]).unwrap();
    assert!(p.exists());
    assert!(!d.path().join("a.wav.part").exists());
}

#[test]
fn rng_matches_splitmix64() {
    let mut r = Rng::new(1);
    assert_eq!(r.next_u64(), 0x910a_2dec_8902_5cc1);
    assert_eq!(r.next_u64(), 0xbeeb_8da1_658e_ec67);
    assert_eq!(Rng::new(2).next_u64(), 0x9758_35de_1c97_56ce);
    assert!((Rng::new(1).random() - 0.566_561_575_172_280_9).abs() < 1e-15);
}

#[test]
fn rng_ranges() {
    let mut r = Rng::new(42);
    let u: Vec<f64> = (0..10_000).map(|_| r.uniform(-1.0, 1.0)).collect();
    assert!(u.iter().all(|&x| (-1.0..1.0).contains(&x)));
    assert!((u.iter().sum::<f64>() / u.len() as f64).abs() < 0.05);
    let mut seen = [false; 3];
    for _ in 0..10_000 {
        let k = r.below(3);
        assert!(k < 3);
        seen[k] = true;
    }
    assert_eq!(seen, [true; 3]);
    let mut lo_hi = (i64::MAX, i64::MIN);
    for _ in 0..10_000 {
        let k = r.range_i64(-8, 8);
        assert!((-8..=7).contains(&k), "{k}");
        lo_hi = (lo_hi.0.min(k), lo_hi.1.max(k));
    }
    assert_eq!(lo_hi, (-8, 7));
}

#[test]
fn events_parse_and_ignore_extra_fields() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("ev.json");
    std::fs::write(
        &p,
        r#"[{"t":1.5,"kind":"pop"},{"t":2,"kind":"mood","mood":"sad","x":1},{"t":3,"kind":"sting","name":"tada"}]"#,
    )
    .unwrap();
    let e = read_events(&p).unwrap();
    assert_eq!(e.len(), 3);
    assert_eq!(
        (e[0].t, e[0].kind.as_str(), e[0].mood.as_deref()),
        (1.5, "pop", None)
    );
    assert_eq!(
        (e[1].t, e[1].kind.as_str(), e[1].mood.as_deref()),
        (2.0, "mood", Some("sad"))
    );
    assert_eq!(
        (e[2].kind.as_str(), e[2].name.as_deref()),
        ("sting", Some("tada"))
    );
    assert!(read_events(&d.path().join("missing.json")).is_err());
}
