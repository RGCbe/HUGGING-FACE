// Its own test binary (its own process), so setting FFMPEG touches no other test.
use vidcore::ffmpeg::{FfmpegError, run};

#[test]
fn missing_binary_is_not_found() {
    // SAFETY: this test binary has a single test, so no other thread reads the environment.
    unsafe { std::env::set_var("FFMPEG", "/nope/ffmpeg") };
    assert!(matches!(
        run(&["-version".as_ref()]),
        Err(FfmpegError::NotFound(_))
    ));
}
