use vidcore::audio::{KEEP_PAUSE, LONG_PAUSE, VOICE_CLEAR, VOICE_POLISH, shorten_pauses};

#[test]
fn voice_polish_wraps_voice_clear() {
    assert_eq!(
        VOICE_CLEAR,
        "highpass=f=170,lowshelf=f=350:g=-9,equalizer=f=1200:t=q:w=1.2:g=7,equalizer=f=2800:t=q:w=1.2:g=2,\
acompressor=threshold=-22dB:ratio=3:attack=5:release=90:makeup=6"
    );
    assert_eq!(
        VOICE_POLISH,
        format!(
            "afftdn=nr=10:nf=-50:tn=1,{VOICE_CLEAR},agate=threshold=0.02:ratio=3:attack=5:release=150:range=0.1"
        )
    );
    assert_eq!(VOICE_POLISH.matches(VOICE_CLEAR).count(), 1);
    assert_eq!((KEEP_PAUSE, LONG_PAUSE), (0.22, 0.32));
}

#[test]
fn shorten_pauses_cuts_only_inner_long_pauses() {
    let mut a = Vec::new();
    for (secs, v) in [
        (0.5, 0.0),
        (0.2, 0.5),
        (0.5, 0.0),
        (0.2, 0.5),
        (0.3, 0.0),
        (0.2, 0.5),
        (0.5, 0.0),
    ] {
        a.extend(std::iter::repeat_n(v as f32, (secs * 1000.0) as usize));
    }
    assert_eq!(a.len(), 2400);
    let out = shorten_pauses(&a, 1000, KEEP_PAUSE, LONG_PAUSE);
    // leading 500 kept, inner 500 → 220, inner 300 kept (0.30 ≤ 0.32), trailing 500 kept
    assert_eq!(out.len(), 500 + 200 + 220 + 200 + 300 + 200 + 500);
    assert!(out[..500].iter().all(|&x| x == 0.0));
    assert!(out[500..700].iter().all(|&x| x == 0.5));
    assert!(out[700..920].iter().all(|&x| x == 0.0));
    assert!(out[920..1120].iter().all(|&x| x == 0.5));
}

#[test]
fn shorten_pauses_leaves_tiny_input() {
    let a: Vec<f32> = (0..25).map(|i| i as f32 / 25.0).collect();
    assert_eq!(shorten_pauses(&a, 1000, KEEP_PAUSE, LONG_PAUSE), a);
}

#[test]
fn shorten_pauses_keeps_samples_after_the_last_full_window() {
    // 2405 samples: the last 5 do not fill a 10 ms window but must not be lost
    let mut a = vec![0.5f32; 2400];
    a.extend([0.25; 5]);
    assert_eq!(shorten_pauses(&a, 1000, KEEP_PAUSE, LONG_PAUSE).len(), 2405);
}
