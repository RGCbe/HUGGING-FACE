# Rust migration, Phase 1a (audio) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `vid clarity`, `vid sfx`, `vid mix`, `vid music`, `vid score` and `vid voice` replace `doodle/clarity.py`, `sfx.py`, `voicefx.py` + `mix.py`, `music.py`, `score.py` and `kural/eleven.py`, with the same command lines, files and checks.

**Architecture:** Shared pieces go in `vidcore`: a WAV writer, a seeded random generator, the render-events format, the voice EQ strings and `shorten_pauses`, and a loudness reading from ffmpeg. Each command is a module of the `vid` library with a thin clap entry in `main.rs`, so tests call the functions directly. Filters, encoding and loudness stay in ffmpeg exactly as the Python used them. The music is synthesised in Rust, and the mood score is written as MIDI and played by rustysynth from the same FluidR3 sound font.

**Tech Stack:**
- Built on Phase 0: Rust 1.97.0, vidcore (http, secrets, ffmpeg) and testserver.
- New crates: rustfft 6.4.1 (clarity spectrum) and rustysynth 1.3.8 (SoundFont player).
- Outside tools: ffmpeg 6.x as a child process, and the `fluid-soundfont-gm` package.

**Spec:** `docs/superpowers/specs/2026-12-08-rust-migration-design.md`. Relevant sections:
- 6.2 (rows for clarity, voicefx/mix, music/score/sfx, eleven)
- 6.3 (audio, SoundFont)
- 6.9 (keys)
- 7, phase 1
- 8 (unit tests against hand-worked examples)

**Not in this plan:** `vid listen` (word timings, listening checks, Tamil check: `doodle/timing.py`, `kural/check.py`, `money/check_voice.py`). It needs whisper.cpp, whose C++ build may not fit the static musl binary. It gets its own plan, Phase 1b, which starts by checking that build.

## Global Constraints

- **Phase 0's Global Constraints all still apply.** These are in `docs/superpowers/plans/2026-12-08-rust-phase-0.md`:
  - no Python
  - toolchain 1.97.0 and `--locked`
  - a `rust/DEPENDENCIES.md` row before any crate is added
  - `rust/scripts/keyscan.sh` → `keyscan: clean` before every push
  - the same environment variable names
  - keys only to their own hosts through `vidcore::http`
  - no key value printed
  - User-Agent `vid/<version>`
- **Same command lines as the Python scripts.** Positional arguments, flag names and defaults are the same, as listed in each task, so a skill only changes `python3 videos/doodle/X.py` to `vid X`. Every flag that takes a number accepts negative values (`--lufs -16`).
- **Audio files Rust writes:**
  - WAV, PCM 16-bit little-endian. This is soundfile's default for `.wav`, and what `sfx.py` and `eleven.py` write.
  - Each sample is clamp(−1, 1)·32767, rounded. This matches soundfile; `sfx.py`'s own writer truncated, which differs by at most 1 in 32767.
  - The rate is 44,100 Hz, except voice pieces: 24,000 Hz mono.
- **When Rust must match Python exactly.** Sample-for-sample equality is required only where Python's result is fixed by math and ffmpeg: the clarity numbers, the mix filter graph, and the `pop` and `ding` sounds.
  - Where Python used numpy's or Python's random generator, or fluidsynth (music, score, and the noise in `stamp` and `whoosh`), Rust uses `vidcore::rng::Rng` and rustysynth instead.
  - In those cases Rust keeps the same structure, notes, timing, levels and length. The same seed always gives the same bytes.
- **New crates allowed:** `rustfft = "=6.4.1"` (Task 1) and `rustysynth = "=1.3.8"` (Task 6). `tempfile` (already checked in Phase 0) becomes a normal dependency of `vid` in Task 3.
- **Loudness comes from ffmpeg's `ebur128` filter**, read the same way as `clarity.py`. There is no `ebur128` crate. This is a ruling against spec 6.3's table: it gives numbers identical to the Python check, with one crate fewer. It goes in the PR report.
- **Sound font:** `/usr/share/sounds/sf2/FluidR3_GM.sf2` from the apt package `fluid-soundfont-gm`, as today. CI installs it.
- **Nothing is deleted or switched in this phase.** The Python files and the skills stay as they are until each pipeline's switch-over (spec 7).

## Review Focus

1. **Lengths shorter than the fades**, such as `vid music OUT 2` or `vid score OUT 1.5`.
   - Expected: a file of exactly the asked length, and no panic. `music.py` crashed on this.
   - Tests: Task 4 and Task 6.
2. **Silent, unreadable or audio-less input to `vid clarity`.**
   - Expected: an `UNCLEAR` line that names the problem, the next file still measured, and exit 1. It must never pass; in Python, a silent file's NaN passed the speech and bass checks.
   - Test: Task 1.
3. **Events at the edges**: `t` at or past the end, `t` < 0, a punchline in the first second, and unknown kinds.
   - Expected for sounds: nothing is placed outside the track, and unknown kinds are ignored.
   - Expected for unknown moods or stings: `vid score` stops before rendering and names the allowed ones.
   - Tests: Tasks 2, 3 and 6.
4. **ElevenLabs failures**: 429/5xx on the speech request, a 401, a voice that is not in the account, and a section number past the end.
   - Expected: 429/5xx retried up to 5 tries. Every other failure stops with a message that names the problem and never contains the key. A bad section number stops before any request.
   - Test: Task 7.
5. **Inputs in other formats**: a stereo 48 kHz voice, music at another rate, and a video file with no audio stream.
   - Expected: `clarity` and `mix` work through ffmpeg's conversion with the same numbers, and a file with no audio is reported, not a crash.
   - Tests: Task 1 and Task 3.

---

## File Structure

```
rust/
  Cargo.toml              + rustfft, rustysynth in [workspace.dependencies]
  DEPENDENCIES.md         + rows for rustfft (and num-complex family) and rustysynth
  README.md               + commands table rows
  vidcore/src/
    ffmpeg.rs             + integrated_lufs
    wav.rs                write_wav_i16, write_wav_pcm16_bytes
    rng.rs                Rng (SplitMix64)
    events.rs             Event, read_events (render.mjs --events JSON)
    audio.rs              VOICE_CLEAR, VOICE_POLISH, shorten_pauses
  vidcore/tests/
    ffmpeg.rs             + integrated_lufs tests
    basics.rs             wav, rng, events
    audio.rs              voice EQ strings, shorten_pauses
  vid/src/
    clarity.rs  sfx.rs  mix.rs  music.rs  voice.rs
    score/mod.rs          stretches, level, render_score
    score/midi.rs         Midi writer
    score/compose.rs      moods, melody, stings
    main.rs, lib.rs       + subcommands and modules
  vid/tests/
    clarity.rs  sfx.rs  mix.rs  music.rs  score_compose.rs  score.rs  voice.rs
.github/workflows/rust.yml  + fluid-soundfont-gm in the apt line
```

---

### Task 1: `vid clarity`

**Files:**
- Create: `rust/vid/src/clarity.rs`, `rust/vid/tests/clarity.rs`
- Modify: `rust/vidcore/src/ffmpeg.rs`, `rust/vidcore/tests/ffmpeg.rs`, `rust/vid/src/main.rs`, `rust/vid/src/lib.rs`, `rust/Cargo.toml`, `rust/vid/Cargo.toml`, `rust/DEPENDENCIES.md`

**Interfaces:**
- Consumes:
  - `vidcore::ffmpeg::decode_audio_f32(path, sample_rate, channels)`
  - `encode_audio_f32(samples, rate, channels, out, codec_args)` (tests only)
- Produces:
  - `vidcore::ffmpeg::integrated_lufs(path: &Path) -> Result<Option<f64>, FfmpegError>`
  - `vid::clarity::Clarity { speech: Option<f64>, bass: Option<f64>, lufs: Option<f64> }`
  - `measure(path: &Path) -> Result<Clarity, FfmpegError>`
  - `problems(c: &Clarity) -> Vec<String>`
  - `line(path: &str, c: &Clarity, problems: &[String]) -> String`
  - Constants `SR = 16000`, `MIN_SPEECH = 35.0`, `MAX_BASS = 10.0`, `LUFS_RANGE = (-16.0, -12.0)`

**The measurement.** This is `clarity.py`'s algorithm, and it must be exact:
1. Decode the file to mono at 16 kHz.
2. Cut frames of n = 2048 samples, starting at 0, 1024, 2048, … while start < len − 2048. This follows Python's `range(0, len - n, n // 2)`, which never includes start = len − n.
3. Keep a frame only if its plain (unwindowed) RMS is above 0.01.
4. Multiply each kept frame by numpy's symmetric Hann window, w[k] = 0.5 − 0.5·cos(2πk/(n − 1)).
5. Take the power |rfft|² for bins k = 0..=1024; bin k is at frequency k·16000/2048.
6. Average the power over the kept frames.
7. A band's share is 100·Σ power(lo ≤ f < hi) / Σ power. Speech is [500, 2000) and bass is [0, 150). Round each to 1 decimal.
8. If no frame is kept, `speech` and `bass` are `None`.

**`integrated_lufs`:**
- Run ffmpeg with `-nostdin -hide_banner -nostats -i PATH -vn -af ebur128 -f null -` at the **default log level**. Phase 0's `BASE_ARGS` set the level to `error`, which hides ebur128's summary.
- Return the last match of `I:\s+(-?[\d.]+) LUFS` in stderr. No match gives `Ok(None)`.
- A failed ffmpeg run gives `Err`.

**Output line.** Same layout as `clarity.py`:
- A pass looks like this:
  - `CLEAR    {path}: {"speech": 47.3, "bass": 2.1, "lufs": -14.0}`
  - The status word is followed by 4 spaces after `CLEAR` and 2 after `UNCLEAR`.
  - The numbers have 1 decimal, and a `None` prints as `null`.
- On a fail, two spaces and the problems joined by `; ` follow. The problems are:
  - `speech range 20.0% < 35.0% (muddy: VOICE_CLEAR missing?)`
  - `bass 16.0% > 10.0% (boomy)`
  - `loudness -10.2 LUFS outside (-16.0, -12.0)` (`unknown` in place of the number when there is none)
  - `no loud part to measure (silent?)` when speech is `None`
- A file that cannot be read gives `UNCLEAR  {path}: could not read: {error}`, and the next file is still measured.
- Two deliberate changes from Python's text:
  - Python wrote `voicefx.VOICE_CLEAR`; Rust drops the Python module name.
  - Python printed `None` for a missing loudness; Rust prints `unknown`.

**CLI:** `vid clarity FILE...` (at least one file). It prints one line per file and exits 1 if any file is UNCLEAR.

- [ ] **Step 1: Check and add rustfft.**
  - Write the `rust/DEPENDENCIES.md` row for `rustfft 6.4.1`, covering `num-complex`, `num-traits`, `num-integer`, `primal-check`, `strength_reduce` and `transpose`. The row records:
    - build scripts: rustfft has none; num-traits/num-integer probe rustc with autocfg (read them)
    - network: none
    - cargo audit + OSV results
    - NVD search
    - security policy
  - Add `rustfft = "=6.4.1"` to `[workspace.dependencies]` and to `vid`.
- [ ] **Step 2: Write the failing tests.** The tests make their audio in Rust and write it with `encode_audio_f32(..., &["-c:a", "pcm_s16le"])` into a temp folder.

```rust
// vidcore/tests/ffmpeg.rs
#[test] fn integrated_lufs_of_known_tones()   // 1 kHz sine, mono 48 kHz, 5 s: amp 0.5 → -9.0 ±0.2; amp 0.25 → -15.0 ±0.2
                                               // (hand-worked: -3.01 + 20·log10(amp); checked with ffmpeg 6.1.1 on 10 Dec 2026)
#[test] fn integrated_lufs_errors_on_missing_file()   // Err(_)

// vid/tests/clarity.rs
#[test] fn speech_tone_is_all_speech()        // 1 kHz, amp 0.25, mono 16 kHz, 5 s: speech >= 99.0, bass <= 0.1,
                                               // lufs -15.0 ±0.2, problems empty, line starts "CLEAR    "
#[test] fn bass_and_speech_split_evenly()     // 100 Hz + 1 kHz, amp 0.2 each: bass 50 ±1, speech 50 ±1;
                                               // problems has exactly one entry starting "bass "... plus any loudness entry
#[test] fn silence_is_unclear_not_a_pass()    // 3 s of zeros: speech None, bass None,
                                               // problems contains "no loud part to measure (silent?)"
#[test] fn numbers_ignore_channels_and_rate() // the 1 kHz tone as stereo 48 kHz: speech and bass within 0.2 of the mono 16 kHz file
#[test] fn line_format_matches_python() {
    let c = Clarity { speech: Some(47.3), bass: Some(2.1), lufs: Some(-14.0) };
    assert_eq!(line("v.mp4", &c, &[]), r#"CLEAR    v.mp4: {"speech": 47.3, "bass": 2.1, "lufs": -14.0}"#);
    let bad = Clarity { speech: Some(20.0), bass: Some(16.0), lufs: None };
    assert_eq!(line("v.mp4", &bad, &problems(&bad)), "UNCLEAR  v.mp4: {\"speech\": 20.0, \"bass\": 16.0, \"lufs\": null}  \
        speech range 20.0% < 35.0% (muddy: VOICE_CLEAR missing?); bass 16.0% > 10.0% (boomy); \
        loudness unknown LUFS outside (-16.0, -12.0)");
}
#[test] fn cli_reports_each_file_and_fails_if_any_fails()
    // `vid clarity good.wav missing.wav silent.wav noaudio.mp4` (noaudio.mp4: 1 s of black video made with ffmpeg lavfi):
    // 4 stdout lines in that order, CLEAR / UNCLEAR could not read / UNCLEAR ... silent / UNCLEAR ...; exit code 1.
    // `vid clarity good.wav` exits 0.
```

- [ ] **Step 3: Run them.**
  - Run: `cd rust && cargo test --locked -p vid --test clarity && cargo test --locked -p vidcore --test ffmpeg`
  - Expected: FAIL. The code does not compile: `clarity` and `integrated_lufs` are not defined yet.
- [ ] **Step 4: Implement** `integrated_lufs`, `vid::clarity`, and the `Clarity { files: Vec<PathBuf> }` subcommand. Use rustfft's `FftPlanner::<f64>` with one forward plan of size 2048, and compute in f64.
- [ ] **Step 5: Run the tests, fmt and clippy.**
  - Run: `cd rust && cargo test --locked && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings`
  - Expected: all PASS, and no warnings.
- [ ] **Step 6: Commit** with the message `vid clarity: phone-speaker voice check`.

### Task 2: `vid sfx`, with the WAV writer, the random generator and the event format

**Files:**
- Create: `rust/vidcore/src/{wav.rs,rng.rs,events.rs}`, `rust/vidcore/tests/basics.rs`, `rust/vid/src/sfx.rs`, `rust/vid/tests/sfx.rs`
- Modify: `rust/vidcore/src/lib.rs`, `rust/vid/src/{main.rs,lib.rs}`

**Interfaces:**
- Produces:
  - `vidcore::wav::write_wav_i16(path: &Path, sample_rate: u32, channels: u16, interleaved: &[f32]) -> io::Result<()>`
    - 44-byte RIFF/WAVE header, then the samples.
    - It writes `<path>.part` and then renames it, so there is never a half file.
  - `vidcore::wav::write_wav_pcm16_bytes(path: &Path, sample_rate: u32, channels: u16, pcm: &[u8]) -> io::Result<()>`
  - `vidcore::rng::Rng`:
    - `new(seed: u64)`
    - `next_u64()` (SplitMix64: add `0x9E3779B97F4A7C15`, then xor-shift-multiply by `0xBF58476D1CE4E5B9` and `0x94D049BB133111EB` with shifts 30, 27, 31)
    - `random() -> f64` = `(next_u64() >> 11) as f64 · 2⁻⁵³`
    - `uniform(lo, hi) -> f64`
    - `below(n: usize) -> usize` = `((next_u64() as u128 · n) >> 64)`
    - `range_i64(lo, hi) -> i64` (half-open, like numpy's `integers(lo, hi)`)
  - `vidcore::events::Event { t: f64, kind: String, mood: Option<String>, name: Option<String> }`
    - Read with `read_events(path: &Path) -> Result<Vec<Event>, EventsError>`.
    - The file is a JSON array; fields other than these are ignored.
  - `vid::sfx` items:
    - constants `SR: u32 = 44100` and `SOUNDS: [&str; 4] = ["pop", "stamp", "whoosh", "ding"]`
    - `sound(kind: &str) -> Option<Vec<f32>>`
    - `track(events: &[Event], seconds: f64) -> Vec<f32>`

**The four sounds.**
- `pop` and `ding` use `sfx.py`'s formulas exactly (lines 21–29 and 59–63).
- `stamp` and `whoosh` keep their formulas, but the noise comes from `Rng::new(2)` and `Rng::new(3)` using `uniform(-1, 1)`.
- Lengths are `int(d·SR)`: pop 3087, stamp 7056, whoosh 19845, ding 39690.

**`track`:**
- The track is `int(seconds·SR)` samples long.
- Each event whose kind is a sound starts at `int(t·SR)`, and is cut at the end of the track.
- Events with `t` < 0 or `t` ≥ seconds are skipped. Python wrapped a negative start round to the end of the track.

**CLI:** `vid sfx EVENTS_JSON SECONDS OUT_WAV` writes mono 44.1 kHz 16-bit audio and prints `wrote OUT_WAV`.

- [ ] **Step 1: Write the failing tests.**

```rust
// vidcore/tests/basics.rs
#[test] fn wav_header_is_pcm16()   // write_wav_i16(p, 44100, 2, &[1.5, -1.5, 0.5, 0.0, 0.25, -0.25]): file is 44 + 12 bytes;
                                   // RIFF size 48, "fmt " size 16, format 1, channels 2, rate 44100, byte rate 176400,
                                   // block align 4, bits 16, "data" size 12; samples 32767, -32767, 16384, 0, 8192, -8192
#[test] fn no_part_file_left()     // after write_wav_i16, "<p>.part" does not exist
#[test] fn rng_matches_splitmix64() {
    let mut r = Rng::new(1);
    assert_eq!(r.next_u64(), 0x910a_2dec_8902_5cc1);
    assert_eq!(r.next_u64(), 0xbeeb_8da1_658e_ec67);
    assert_eq!(Rng::new(2).next_u64(), 0x9758_35de_1c97_56ce);
    assert!((Rng::new(1).random() - 0.566_561_575_172_280_9).abs() < 1e-15);
}
#[test] fn rng_ranges()            // 10,000 draws each: uniform(-1,1) in [-1,1) with mean within ±0.05 of 0;
                                   // below(3) hits 0, 1, 2 only; range_i64(-8, 8) in -8..=7
#[test] fn events_parse_and_ignore_extra_fields()
    // [{"t":1.5,"kind":"pop"},{"t":2,"kind":"mood","mood":"sad","x":1},{"t":3,"kind":"sting","name":"tada"}]

// vid/tests/sfx.rs
#[test] fn sounds_have_python_lengths()   // 3087, 7056, 19845, 39690; sound("punch") is None
#[test] fn pop_and_ding_follow_the_formula() {
    let pop = sound("pop").unwrap();
    assert!((pop[0] - 0.070_332).abs() < 1e-5);   // 0.55·sin(2π·900/44100): the phase moves before the first sample
    let ding = sound("ding").unwrap();
    assert_eq!(ding[0], 0.0);
    assert!(ding.iter().all(|x| x.abs() <= 0.49));   // 0.35 + 0.1 + 0.04
}
#[test] fn noise_sounds_are_seeded()      // two calls of sound("stamp") are equal; peak of stamp in (0.3, 0.95)
#[test] fn track_places_cuts_and_skips() {
    // seconds 1.0 → 44100 samples. Events: pop at 0.5 → track[22050] == pop[0];
    // ding at 0.95 → cut, no panic; pop at 5.0 and pop at -1.0 → nothing; kind "punch" → nothing.
}
#[test] fn cli_writes_mono_wav()          // `vid sfx ev.json 2 out.wav`: 44 + 2·88200 bytes; stdout "wrote out.wav"
```

- [ ] **Step 2: Run them.**
  - Run: `cd rust && cargo test --locked -p vidcore --test basics && cargo test --locked -p vid --test sfx`
  - Expected: FAIL. The modules do not exist yet.
- [ ] **Step 3: Implement** `wav`, `rng`, `events` and `vid::sfx`, plus the `Sfx { events, seconds, out }` subcommand.
- [ ] **Step 4: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 5: Commit** with the message `vid sfx; vidcore wav, rng and render events`.

### Task 3: Voice EQ and `vid mix`

**Files:**
- Create: `rust/vidcore/src/audio.rs`, `rust/vidcore/tests/audio.rs`, `rust/vid/src/mix.rs`, `rust/vid/tests/mix.rs`
- Modify: `rust/vidcore/src/lib.rs`, `rust/vid/src/{main.rs,lib.rs}`, `rust/vid/Cargo.toml` (tempfile becomes a normal dependency), and the tempfile row in `rust/DEPENDENCIES.md` ("also used at run time by `vid mix`")

**Interfaces:**
- Consumes: `vid::sfx::{SOUNDS, track}`, `vidcore::wav::write_wav_i16`, `vidcore::events::read_events`, `vidcore::ffmpeg::{run, probe_duration}`
- Produces:
  - `vidcore::audio::VOICE_CLEAR: &str`, character for character as in `voicefx.py`
  - `vidcore::audio::VOICE_POLISH: &str` = `"afftdn=nr=10:nf=-50:tn=1," + VOICE_CLEAR + ",agate=threshold=0.02:ratio=3:attack=5:release=150:range=0.1"`
  - `vidcore::audio::shorten_pauses(a: &[f32], sr: u32, keep: f64, longer: f64) -> Vec<f32>`, with `KEEP_PAUSE = 0.22` and `LONG_PAUSE = 0.32`
  - `vid::mix::MixOptions { music_gain: f64, lufs: f64, events: Option<PathBuf>, sfx_gain: f64, stings: Option<PathBuf>, sting_gain: f64, plain_voice: bool }`. Defaults are 0.30, −14, None, 0.5, None, 0.35, false.
  - `music_filter(gain: f64, punches: &[f64]) -> String`
  - `graph(o: &MixOptions, punches: &[f64], with_sfx: bool) -> String`
  - `mix(voice: &Path, music: &Path, out: &Path, o: &MixOptions) -> Result<(), MixError>`

**`shorten_pauses`.** This is `voicefx.py`'s algorithm, exactly:
1. If len < 3w, return the input unchanged, with w = int(0.01·sr).
2. Compute the RMS of each 10 ms window, over windows starting at i·w for i·w ≤ len − w.
3. A window is quiet if its RMS < max(max RMS·0.03, 0.002).
4. Walk the runs of equal quietness. A quiet run is cut to the first int(keep·sr) samples when all of these hold:
   - it does not start at the first window
   - it does not reach the last window
   - (run length)·0.01 > longer
5. The last run also carries the samples after the last full window.

**Mix graph.** This copies `mix.py`'s graph and order:
- The input numbers are: voice 0, music 1, the sfx WAV next if `with_sfx`, then stings.
- Punch times are printed with `{:.3}`, and RAMP as `0.12`. Gains and LUFS use Rust's `{}` for f64 (`0.3`, `-14`).
- The constants are PUNCH_BEFORE 0.9, PUNCH_AFTER 0.5 and RAMP 0.12.
- ffmpeg runs with `-filter_complex GRAPH -map [out] -ar 44100 -c:a aac -b:a 192k OUT`.

**Sound effects in the mix:**
- They are added only if an event's kind is in `SOUNDS`.
- The voice length comes from `probe_duration`.
- The sfx track is written to a temp folder that is removed afterwards.
- On success the command prints `wrote OUT`.

**CLI:** `vid mix VOICE MUSIC OUT [--music-gain 0.30] [--lufs -14] [--events E] [--sfx-gain 0.5] [--stings S] [--sting-gain 0.35] [--plain-voice]`

- [ ] **Step 1: Write the failing tests.**

```rust
// vidcore/tests/audio.rs
#[test] fn voice_polish_wraps_voice_clear()   // exact strings; VOICE_POLISH contains VOICE_CLEAR once
#[test] fn shorten_pauses_cuts_only_inner_long_pauses() {
    // sr 1000 (w = 10). Pieces, in order: 0.5 s silence, 0.2 s of 0.5, 0.5 s silence, 0.2 s of 0.5,
    // 0.3 s silence, 0.2 s of 0.5, 0.5 s silence.
    // Leading 500 kept, inner 500 → 220, inner 300 kept (0.30 ≤ 0.32), trailing 500 kept:
    // output length 500+200+220+200+300+200+500 = 2120
}
#[test] fn shorten_pauses_leaves_tiny_input()  // 25 samples at sr 1000 come back unchanged

// vid/tests/mix.rs
#[test] fn graph_matches_python_default() {
    assert_eq!(graph(&MixOptions::default(), &[], false),
      "[0:a]aformat=sample_rates=44100:channel_layouts=stereo,afftdn=nr=10:nf=-50:tn=1,highpass=f=170,\
lowshelf=f=350:g=-9,equalizer=f=1200:t=q:w=1.2:g=7,equalizer=f=2800:t=q:w=1.2:g=2,\
acompressor=threshold=-22dB:ratio=3:attack=5:release=90:makeup=6,agate=threshold=0.02:ratio=3:attack=5:release=150:range=0.1,\
loudnorm=I=-16:TP=-2:LRA=11,aformat=sample_rates=44100,asplit=2[v][key];\
[1:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.3[m];\
[m][key]sidechaincompress=threshold=0.03:ratio=3:attack=30:release=900[duck];\
[v][duck]amix=inputs=2:duration=first:normalize=0,loudnorm=I=-14:TP=-1.5:LRA=11[out]");
}
#[test] fn music_filter_with_two_punches() {
    assert_eq!(music_filter(0.3, &[5.0, 12.25]),
      "volume=0.3,volume='1-clip(max(min((t-4.100)/0.12,(5.500-t)/0.12),min((t-11.350)/0.12,(12.750-t)/0.12)),0,1)':eval=frame");
}
#[test] fn graph_numbers_sfx_and_sting_inputs()  // with_sfx + stings: contains
    // "[2:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.5[fx];",
    // "[3:a]aformat=sample_rates=44100:channel_layouts=stereo,volume=0.35[st];",
    // "[v][duck][fx][st]amix=inputs=4:duration=first:normalize=0,"
#[test] fn plain_voice_skips_polish()             // --plain-voice graph has no "afftdn" and no "agate"
#[test] fn mix_output_is_as_long_as_the_voice()
    // voice: 4 s, mono 24 kHz, bursts of 300 Hz + 1.2 kHz; music: 10 s stereo 48 kHz noise-free chord.
    // out.m4a: probe_duration within 0.1 s of 4.0; integrated_lufs within -14 ±1.5
#[test] fn mix_adds_sound_effects()   // events [{"t":1,"kind":"pop"},{"t":2,"kind":"punch"}] → runs, duration within 0.1 s of the voice
#[test] fn cli_accepts_negative_lufs() // `vid mix v.wav m.wav o.m4a --lufs -16` exits 0
```

- [ ] **Step 2: Run them.**
  - Run: `cd rust && cargo test --locked -p vidcore --test audio && cargo test --locked -p vid --test mix`
  - Expected: FAIL. The code is not written yet.
- [ ] **Step 3: Implement** `vidcore::audio`, `vid::mix`, and the `Mix` subcommand (with `allow_negative_numbers` on the number flags).
- [ ] **Step 4: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 5: Commit** with the message `vid mix: voice polish, ducking, punchline pauses, effects`.

### Task 4: `vid music`

**Files:**
- Create: `rust/vid/src/music.rs`, `rust/vid/tests/music.rs`
- Modify: `rust/vid/src/{main.rs,lib.rs}`

**Interfaces:**
- Consumes: `vidcore::rng::Rng`, `vidcore::wav::write_wav_i16`
- Produces: `vid::music::MusicOptions { bpm: f64, seed: u64 }` (defaults 104 and 1), and `render_music(seconds: f64, o: &MusicOptions) -> Vec<f32>`, which returns interleaved stereo at 44.1 kHz.

**How the music is built.** Follow `music.py` lines 26–118 in order:
- the buffer of int((seconds + 2)·SR) frames
- `add` with the pan law L·√(0.5(1 − pan)), R·√(0.5(1 + pan))
- the instruments: Karplus-Strong `pluck` (period int(SR/f), damping 0.996), `marimba`, `whistle`, `tick` (the difference of uniform noise) and `kick`
- the `progression` and `tune` tables, copied verbatim
- ceil(seconds/bar) bars, and the per-bar parts

**Ending the piece:**
- Crop to int(seconds·SR) frames.
- Fade in over 1.5 s and out over 3.0 s, each clamped to the length. This is the fix for short pieces: the envelope is the product of both fades.
- Divide by (peak + 1e-9), then multiply by 0.8.

**Random numbers.** One `Rng::new(seed)` serves the whole piece, drawn in call order, like numpy's single generator.

**CLI:** `vid music OUT_WAV SECONDS [--bpm 104] [--seed 1]` writes 16-bit stereo and prints `wrote {out}: {seconds:.1}s at {bpm:.0} bpm`.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn length_is_exact()                       // 10 s → 882,000 samples (441,000 frames × 2)
#[test] fn peak_is_point_eight()                   // max |x| within 1e-6 of 0.8
#[test] fn same_seed_same_audio_other_seed_differs()
#[test] fn short_piece_does_not_panic()           // 2.0 s → 176,400 samples; first frame 0.0; last frame |x| < 1e-3
#[test] fn fades_in_and_out()                      // RMS of first 0.1 s and of last 0.1 s < RMS of seconds 4–5 divided by 4 (10 s piece)
#[test] fn cli_writes_16bit_stereo()               // header channels 2, rate 44100, data 10·44100·4 bytes;
                                                   // stdout "wrote out.wav: 10.0s at 104 bpm"
```

- [ ] **Step 2: Run them.**
  - Run: `cd rust && cargo test --locked -p vid --test music`
  - Expected: FAIL. `music` does not exist yet.
- [ ] **Step 3: Implement** `vid::music` and the `Music` subcommand.
- [ ] **Step 4: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 5: Commit** with the message `vid music: the explainer loop`.

### Task 5: Score composition (MIDI writer, harmony, moods, stings)

**Files:**
- Create: `rust/vid/src/score/{mod.rs,midi.rs,compose.rs}`, `rust/vid/tests/score_compose.rs`
- Modify: `rust/vid/src/lib.rs`

**Interfaces:**
- Consumes: `vidcore::rng::Rng`
- Produces:
  - `vid::score::midi::vlq(n: u32) -> Vec<u8>`
  - `Midi::new(bpm: f64)`
  - `Midi::program(ch: u8, prog: u8, volume: u8)`. Callers pass 100 where Python used the default.
  - `Midi::note(ch: u8, beat: f64, dur: f64, pitch: i32, vel: i32)`
  - `Midi::notes() -> Vec<Note>`, where `Note { ch: u8, on: u32, off: u32, pitch: u8, vel: u8 }`
  - `Midi::to_bytes() -> Vec<u8>`
  - `Midi::end_seconds() -> f64`: the time of the last event, at the file's tempo
  - `vid::score::compose::MOODS: [&str; 11]` and `STINGS: [&str; 4]`, in `score.py`'s order
  - `compose(mood: &str, m: &mut Midi, bars: usize, rng: &mut Rng) -> u32`, which returns the mood's bpm
  - `sting(m: &mut Midi, name: &str)`
  - `chord(key: i32, root: i32, quality: &str, octave: i32) -> Vec<i32>`
  - `in_scale(key: i32, scale: &str, lo: i32, hi: i32) -> Vec<i32>`

**The MIDI writer.** This is `score.py` lines 40–74, and the bytes must be exact:
- format 0, one track, 480 ticks per beat
- the tempo meta event int(60e6/bpm) in 3 bytes
- on = int(beat·480) and off = int((beat + dur)·480)
- events sorted stably by (tick, kind), where tempo is 0, program/volume 1, note off 2 and note on 3
- pitches outside 0–127 and dur ≤ 0 are skipped; velocity is clamped to 1–127
- delta times as VLQ, then end of track

**What to copy verbatim from `score.py`:**
- the harmony tables: lines 78–91 (`QUALITY`, `SCALE`, drum numbers, `chord`, `in_scale`)
- `melody`: lines 93–116
- the eleven composers: lines 119–316
- `sting`: lines 322–347

`rng.integers(k)` becomes `rng.below(k)`, `rng.integers(-8, 8)` becomes `rng.range_i64(-8, 8)`, and `rng.random()` becomes `rng.random()`.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn vlq_matches_the_midi_spec() {
    assert_eq!(vlq(0), [0x00]); assert_eq!(vlq(0x7F), [0x7F]); assert_eq!(vlq(0x80), [0x81, 0x00]);
    assert_eq!(vlq(0x3FFF), [0xFF, 0x7F]); assert_eq!(vlq(0x4000), [0x81, 0x80, 0x00]);
}
#[test] fn one_note_file_bytes() {
    let mut m = Midi::new(120.0);
    m.program(0, 45, 100);
    m.note(0, 1.0, 0.5, 60, 90);
    let mut want = b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk\0\0\0\x1c".to_vec();
    want.extend([0x00, 0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20,   // tempo 500,000 µs
                 0x00, 0xC0, 0x2D, 0x00, 0xB0, 0x07, 0x64,   // program 45, volume 100
                 0x83, 0x60, 0x90, 0x3C, 0x5A,               // +480: note on 60, velocity 90
                 0x81, 0x70, 0x80, 0x3C, 0x00,               // +240: note off
                 0x00, 0xFF, 0x2F, 0x00]);
    assert_eq!(m.to_bytes(), want);
}
#[test] fn bad_notes_skipped_and_velocity_clamped()  // pitch 128 / -1 / dur 0 skipped; vel 200 → 127, vel 0 → 1
#[test] fn note_off_comes_before_note_on_at_the_same_tick()
#[test] fn every_mood_has_its_tempo()
    // playful 112, curious 96, sneaky 104, suspense 84, dramatic 100, triumphant 108, sad 66, warm 92,
    // silence 90, beat 96, beat_warm 90; 8 bars give notes for every mood but silence (0 notes)
#[test] fn melody_phrases_end_on_the_root()
    // playful, 8 bars, seed 5: on channel 1, bars 3 and 7 each hold exactly one note, starting at beat 12 and 28
    // (ticks 5760 and 13440), 1.8 beats long (3 beats × staccato 0.6: off − on within 1 tick of 864);
    // its pitch class is 7 (key 60 + root 7)
#[test] fn end_seconds_is_the_last_note_off()   // the one-note file above: 1.5 beats at 120 bpm = 0.75 s
#[test] fn melody_stays_in_its_range()        // playful channel 1 pitches within 48..=67
#[test] fn every_sting_writes_notes()         // rimshot, wahwah, tada, hit: at least 1 note each
#[test] fn same_seed_same_bytes()
```

- [ ] **Step 2: Run them.**
  - Run: `cd rust && cargo test --locked -p vid --test score_compose`
  - Expected: FAIL. The score modules do not exist yet.
- [ ] **Step 3: Implement** `score::midi` and `score::compose`.
- [ ] **Step 4: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 5: Commit** with the message `vid score: MIDI writer and the mood composers`.

### Task 6: Score rendering and `vid score`

**Files:**
- Modify: `rust/vid/src/score/mod.rs`, `rust/vid/src/main.rs`, `rust/Cargo.toml`, `rust/vid/Cargo.toml`, `rust/DEPENDENCIES.md`, `.github/workflows/rust.yml` (add `fluid-soundfont-gm` to the apt line)
- Create: `rust/vid/tests/score.rs`

**Interfaces:**
- Consumes: Task 5's `Midi`, `compose` and `sting`; `vidcore::events::Event`; `Rng`; `write_wav_i16`
- Produces:
  - `vid::score::Stretch { t0: f64, t1: f64, mood: String }`
  - `stretches(events: &[Event], seconds: f64) -> Vec<Stretch>`
  - `check_names(events: &[Event]) -> Result<(), ScoreError>`
  - `level(stereo: &mut [f32], rms_db: f64)`
  - `ScoreOptions { seed: u64, sf2: PathBuf }`, with defaults 1 and `/usr/share/sounds/sf2/FluidR3_GM.sf2`
  - `render_score(seconds: f64, events: &[Event], o: &ScoreOptions) -> Result<Score, ScoreError>`, where `Score { music: Vec<f32>, stings: Option<Vec<f32>>, log: Vec<String> }` is interleaved stereo at 44.1 kHz

**What to follow.** `score.py`'s `level`, `stretches` and `main` (lines 360–437), with these replacements:
- **Playing a piece.** Load the SoundFont once (`Arc<SoundFont>`). For each piece, make a new `Synthesizer` with `SynthesizerSettings::new(44100)`; reverb and chorus stay on, like fluidsynth's defaults. Then:
  1. `MidiFile::new(&mut Cursor::new(midi.to_bytes()))`
  2. `MidiFileSequencer::play(.., false)`
  3. render exactly int((stop − start)·SR) frames.
- `level()` and the −20 dB (music) / −18 dB (stings) targets set the volume, so fluidsynth's `-g 0.7` has no counterpart.
- **Mood names** are checked before the sound font is loaded. The error reads `unknown moods or stings: spooky; use playful, curious, sneaky, suspense, dramatic, triumphant, sad, warm, silence, beat, beat_warm and rimshot, wahwah, tada, hit`.
- **Missing sound font:** `sound font not found: PATH (install fluid-soundfont-gm)`.
- **Per stretch k:**
  - start = max(0, t0 − 1.2) and stop = min(seconds + 1, t1 + 1.2)
  - find the tempo the way Python does: compose one bar into a scratch `Midi::new(100.0)` with `Rng::new(0)`
  - bars = ceil((stop − start)/(240/bpm)) + 1
  - compose into `Midi::new(bpm)` with `Rng::new(seed·100 + k)`
  - a `silence` piece is zeros
  - render the piece to int((stop − start)·SR) frames, then apply the fades exactly as `main`'s `if t0 > 0` (sine fade-in) and `if t1 < a.seconds` (cosine fade-out) blocks do
- **Sting length.** fluidsynth rendered each sting until its MIDI ended. Rust renders int((`end_seconds()` + 1.0)·SR) frames, so the last notes get one second to ring out.
- **Output.**
  - The music track is int((seconds + 1)·SR) frames, scaled by 1/max(1, peak/0.9).
  - Each sting is rendered in `Midi::new(120.0)` at −18 dB and scaled by 1/max(1, peak/0.9). It is added at int(t·SR), and the stings track is clipped to ±0.95.
- **Log line:** `format!("  {t0:6.1}-{t1:6.1}s {mood} at {bpm} bpm")`

**CLI:**
- Usage: `vid score OUT_WAV SECONDS [--events E] [--seed 1] [--sf2 PATH]`
- It writes `OUT_WAV`, plus `<OUT without extension>_stings.wav` when there are sting events.
- It prints the log lines, then `wrote OUT_WAV`, adding ` and its stings` when there are stings.

- [ ] **Step 1: Check and add rustysynth.**
  - Write the `DEPENDENCIES.md` row for `rustysynth 1.3.8`:
    - no build script and no dependencies
    - it reads only the sound font and MIDI bytes it is given
    - cargo audit + OSV, NVD, licence, and security policy
  - Add `rustysynth = "=1.3.8"`.
  - Install `fluid-soundfont-gm` in this environment: `apt-get install -y fluid-soundfont-gm`.
- [ ] **Step 2: Write the failing tests.** Tests that render call a helper that panics with `install fluid-soundfont-gm` if the sound font is missing. They are never skipped silently.

```rust
#[test] fn stretches_fold_short_and_repeated_moods()
    // moods at 0 suspense, 10 curious, 11.5 sad, 20 sad; seconds 30 → [(0, 11.5, suspense), (11.5, 30, sad)]
#[test] fn no_mood_events_is_playful()             // [] , 12 → [(0, 12, playful)]
#[test] fn late_first_cue_starts_at_zero()         // one mood at 5.0 "sad", 20 → [(0, 20, sad)]
#[test] fn unknown_names_stop_before_rendering()   // mood "spooky", sf2 path that does not exist:
                                                   // error starts "unknown moods or stings: spooky; use playful"
#[test] fn level_sets_rms()                        // 1000 frames of 0.5: after level(-20) RMS 0.1 ±1e-6; all-zero input unchanged
#[test] fn score_length_and_peak()                 // 12 s, moods [0 playful, 6 sad], seed 1: music len int(13·44100)·2;
                                                   // peak <= 0.9 + 1e-6 and > 0.3; stings None
#[test] fn same_seed_same_audio()
#[test] fn stings_land_on_time()                   // rimshot at 2.0: stings Some; |x| < 1e-4 over the first 1.9 s; peak <= 0.95
#[test] fn short_score_does_not_panic()            // 1.5 s, no events
#[test] fn cli_writes_music_and_stings()
    // `vid score out.wav 5 --events ev.json` (ev: one tada at 1.0): out.wav and out_stings.wav exist;
    // stdout contains "     0.0-   5.0s playful at 112 bpm" and ends with "wrote out.wav and its stings"
```

- [ ] **Step 3: Run them.**
  - Run: `cd rust && cargo test --locked -p vid --test score`
  - Expected: FAIL. `render_score` does not exist yet.
- [ ] **Step 4: Implement** the rendering and the `Score` subcommand, and add `fluid-soundfont-gm` to the CI apt line.
- [ ] **Step 5: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 6: Commit** with the message `vid score: moods played from the FluidR3 sound font`.

### Task 7: `vid voice` (ElevenLabs)

**Files:**
- Create: `rust/vid/src/voice.rs`, `rust/vid/tests/voice.rs`
- Modify: `rust/vid/src/{main.rs,lib.rs}`

**Interfaces:**
- Consumes: `vidcore::http::{Http, Req, HttpError}`, `vidcore::secrets` (the `ELEVENLABS_API_KEY` rule: host `api.elevenlabs.io`, header `xi-api-key`), and `write_wav_pcm16_bytes`
- Produces:
  - `vid::voice::ELEVEN_API = "https://api.elevenlabs.io/v1/"`
  - `VoiceOptions { seed: u64, voice: String, model: String, stability: f64, similarity: f64, tries: u32, backoff: Duration }`. Defaults: 7, "Manoj kumar T", "eleven_v4", 0.3, 0.9, 5 and 3 s.
  - `act(line: &str) -> (String, Option<String>)`, which returns the text sent and the mood
  - `parse_sections(s: &str) -> Result<Vec<usize>, VoiceError>`
  - `Eleven::new(http: Http, base: Url)`
  - `Eleven::voice_id(&self, name: &str) -> Result<String, VoiceError>`
  - `Eleven::speak(&self, voice_id: &str, text: &str, o: &VoiceOptions) -> Result<Vec<u8>, VoiceError>`
  - `run_voice(e: &Eleven, pieces: &Path, out_dir: &Path, sections: &[usize], o: &VoiceOptions, log: &mut dyn std::io::Write) -> Result<(), VoiceError>`, which writes one line to `log` as each section finishes (`main` passes stdout)

**Behaviour.** This follows `eleven.py`.
- **Emotion tags:**
  - The tag pattern is `^\[([a-z]+)\]\s*`.
  - The tag map is: excited→`[excited]`, funny→`[playful]`, mysterious→`[mysterious]`, shocked→`[surprised]`, serious→`[serious]`, warm→`[warmly]`, sad→`[sad]`, curious→`[curious]`.
  - An unknown tag is removed and nothing is put in its place, but the mood is still printed.
- **Finding the voice:**
  - `GET {base}voices` with the key.
  - Match the name, trimmed and case-insensitive, or the `voice_id` itself.
  - If none matches: `no voice named "X" in this ElevenLabs account: [names of voices whose category is not "premade"]`.
- **Speaking:**
  - `POST {base}text-to-speech/{id}?output_format=pcm_24000` with the key and a 180 s timeout.
  - The body is `{"text", "model_id", "seed", "voice_settings": {"stability", "similarity_boost"}}`.
- **Retries.** Both requests (voices and speech) share one rule, as in `eleven.py`'s `call`:
  - A 429, 500, 502, 503 or 504, or a network error, is retried with a `backoff·2^k` wait, up to `tries` attempts.
  - Any other status stops with `ElevenLabs {path without query}: HTTP {code} {first 300 bytes of the body, lossy UTF-8}`. That text goes through `KeyRules::redact`.
- **Sections:**
  - `"1, 3"` gives `[1, 3]`.
  - Lines are the non-blank lines of PIECES, trimmed.
  - Every section number is checked before any request, even the voices lookup. A bad one gives `section 5 is not in PIECES (3 lines)`.
- **Output:**
  - `OUT_DIR/sec_NN.wav` holds a WAV header (24 kHz, mono, 16-bit) and the bytes as received.
  - The printed line is `section {n}: {bytes/48000:.1}s in {secs:.0}s (eleven {model}, seed {seed}{, mood})`.
- **The key** comes only from `ELEVENLABS_API_KEY`. `.env.local` is not read: CLAUDE.md keeps keys in the environment.
  - If the key is missing, `main` stops before any request with `ELEVENLABS_API_KEY is not set: add it in the cloud environment's settings (a new session picks it up). Never paste it into the chat.`

**CLI:** `vid voice PIECES OUT_DIR --sections 1,3 [--seed 7] [--voice "Manoj kumar T"] [--model eleven_v4] [--stability 0.3] [--similarity 0.9]`

- [ ] **Step 1: Write the failing tests.** They use testserver, with the `ELEVENLABS_API_KEY` rule pointed at `http://127.0.0.1:<port>` the way `vidcore/tests/hub.rs` points `HF_TOKEN`. The base is `{server}/v1/`, and the backoff is 10 ms.

```rust
#[test] fn act_maps_tags() {
    assert_eq!(act("[funny] Rank F."), ("[playful] Rank F.".into(), Some("funny".into())));
    assert_eq!(act("[odd] Hi"), ("Hi".into(), Some("odd".into())));
    assert_eq!(act("Hi"), ("Hi".into(), None));
}
#[test] fn parse_sections_trims()                    // "1, 3" → [1, 3]; "" and "a" → Err
#[test] fn writes_one_wav_per_section()
    // GET /v1/voices → {"voices":[{"voice_id":"V1","name":"Manoj kumar T","category":"cloned"}]};
    // POST /v1/text-to-speech/V1 → 200 with 4800 bytes. PIECES: "one\n\n[warm] two\n"; sections [2].
    // OUT/sec_02.wav is 44 + 4800 bytes, rate 24000, mono, 16-bit; the POST body is
    // {"text":"[warmly] two","model_id":"eleven_v4","seed":7,"voice_settings":{"stability":0.3,"similarity_boost":0.9}};
    // the query is output_format=pcm_24000; both requests carry xi-api-key;
    // the line written to log is "section 2: 0.1s in 0s (eleven eleven_v4, seed 7, warm)\n"
#[test] fn busy_answers_are_retried()      // POST 503, 429, then 200: success after 3 POSTs
#[test] fn unauthorised_stops_without_the_key()   // POST 401 "invalid key": error contains "HTTP 401"
                                                  // and not the test key value
#[test] fn unknown_voice_lists_own_voices()       // voices premade "Rachel", cloned "Other":
                                                  // error contains "Other" and not "Rachel"
#[test] fn section_past_the_end_sends_nothing()   // sections [3], two lines: Err, server saw 0 requests
```

- [ ] **Step 2: Run them.**
  - Run: `cd rust && cargo test --locked -p vid --test voice`
  - Expected: FAIL. `voice` does not exist yet.
- [ ] **Step 3: Implement** `vid::voice` and the `Voice` subcommand.
- [ ] **Step 4: Run the tests, fmt and clippy.** Run the same commands as Task 1 Step 5. Expected: all PASS.
- [ ] **Step 5: Commit** with the message `vid voice: the owner's ElevenLabs voice, acted from emotion tags`.

### Task 8: Phase 1a finish (docs, security report, live checks, hand-off)

**Files:**
- Modify: `rust/README.md` (commands table rows, each naming the Python file it replaces) and `rust/DEPENDENCIES.md` ("Last full check")

- [ ] **Step 1: Full dependency check.**
  - Run `cargo audit` → `0 vulnerabilities`, and osv-scanner on `Cargo.lock` → no issues.
  - Search the NVD for rustfft, rustysynth and num-complex, and compare any CVE's versions with ours.
  - Date the rows.
- [ ] **Step 2: Live checks.** No Python is run. Private media stays in the scratchpad and is deleted afterwards.
  1. Pull `out/ta/video.mp4` read-only from three Shorts in `Rggroups/manoj-explains-work`. Use the smallest finished folders, such as `cap-lift-hammer`, `doom-hates-reed` and `doomsday-trailer-eggs`.
     - Run `vid clarity` on each.
     - Expected: `CLEAR` for each Short made after the clarity rule of 22 Nov 2026.
     - If one fails, look at which number is near its limit and report it. Do not change the thresholds.
  2. Find one Short's voice piece with `vid work ls`, and pull it read-only. Make a 30 s `beat` score with `vid score`, then `vid mix` the voice over it.
     - Expected: `vid clarity` on the mix is `CLEAR`. This is the owner's real voice through the Rust polish.
  3. Make one live `vid voice` call on a one-line file `வணக்கம்`. This costs a few ElevenLabs characters.
     - Expected: `sec_01.wav` lasts over 0.3 s according to `probe_duration`.
     - No key appears in the output.
- [ ] **Step 3: Final checks and push.**
  - Run `cargo fmt --check`, clippy `-D warnings` and `cargo test --locked`.
  - Run `rust/scripts/keyscan.sh` → `keyscan: clean`, then push.
  - Wait for CI (check and release).
  - Add a "Phase 1a" section to the PR body covering:
    - what was built
    - tests
    - the ebur128 ruling
    - the live results
    - the security report (verified versus not run)
- [ ] **Step 4: Report to the owner** in simple English:
  - what now works (no channel comes back in phase 1)
  - the live results
  - that `vid listen` (Phase 1b) is next
