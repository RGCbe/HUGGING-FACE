# Moving every project from Python to Rust: design

Status: waiting for the owner's approval (8 Dec 2026).

## 1. Intent

On 8 Dec 2026 the owner decided that **from now on every project uses Rust, and no Python is allowed**
("i want to use rust from onwards for all project no python is allowed"). Before deciding, he heard the trade-offs:
the heavy work is already done by ffmpeg, a browser, Whisper and web APIs, so Rust will not make a video much faster
at today's scale, and a rewrite costs many sessions. He chose one language everywhere anyway. He also paused every
scheduled job while the move happens.

This document is how the move is done, so that a builder can plan and carry it out without going back to the owner
except where section 11 says so.

## 2. Goals, non-goals, anti-goals

**Goals**
- Every program in this repository that runs today in Python (about 100 files, about 16,000 lines) or in the
  JavaScript doodle engine is replaced by Rust, and the Python files are deleted once their Rust replacement has
  proved itself.
- Each channel makes **the same videos as before**: same look, same voice clarity, same checks, same upload details.
- Each channel comes back as soon as its own Rust pipeline passes, not when the whole move is finished.
- New projects (such as the planned public video app) start in Rust.

**Non-goals**
- Changing what the videos are: scripts, styles, schedules, channel rules and owner's rules stay as they are.
- Speed for its own sake. Faster is welcome; equal is fine.
- Rewriting tools that are not Python: ffmpeg (C) stays an outside program, and web APIs (YouTube, ElevenLabs,
  Cloudflare, Hugging Face Hub, Meta, Gemini) stay web APIs.

**Anti-goals (a failure even if the code compiles)**
- A video that looks or sounds worse than the Python version did, or skips a check (clarity, listening check,
  picture rules, safe band, sources).
- A channel left silent for weeks because everything waits for everything else.
- A key printed, logged or sent to a host it does not belong to (CLAUDE.md rules apply unchanged).
- Python sneaking back in: no `pip install`, no Python one-offs in scheduled runs, no Python helper "just for now".

## 3. Constraints

- **Security rules in CLAUDE.md apply to every crate.** Each new dependency is checked (install scripts / build
  scripts, where data goes, defaults, known vulnerabilities via the OSV scanner on `Cargo.lock` and `cargo audit`,
  a security policy) and pinned in `Cargo.lock`. Model files are pinned by revision and SHA-256, as today.
- **The repository is public**: no keys, no private media, key-pattern search over every diff before a push.
- **Scheduled runs are cloud sessions** that clone the repo each time; they must start fast. Compiling the whole
  workspace on every run is too slow, so runs use a prebuilt binary (section 6.8).
- **The owner's VPS** posts to Facebook and Instagram and must keep doing so; this session cannot reach it.
- **Some paused projects depend on AI models that only run as Python** on Hugging Face ZeroGPU Spaces, which
  accept only Gradio (Python) apps: Wan 2.x and SkyReels video clips, LongCat lip-sync, Animagine panels, Seed-VC
  and ACE-Step for songs, Qwen3-TTS and Chatterbox for Super Kural. These cannot simply be "ported" (section 7, phase 9).
- **The owner's picture Space** (Rggroups/pictures) is a Python Gradio app and is paused (no HF PRO). Pictures come
  from Cloudflare Workers AI over its web API, which needs no Python.

## 4. Approaches considered

| Approach | What it means | Trade-off |
|---|---|---|
| **A. Full rewrite in Rust (chosen by the owner)** | Every program becomes Rust; Python is deleted | One language everywhere; costs many sessions, and the videos stop until each pipeline is ported |
| B. Rust for new code only (the app server) | Video engine stays Python; Rust where it pays most | Cheapest and least risky; rejected because the owner wants no Python at all |
| C. Keep Python | Nothing changes | Rejected by the owner |

## 5. What exists today

Active pipelines (all paused on 8 Dec 2026), about 55 files and 8,000 lines:

| Pipeline | Entry points today | Shared pieces it uses |
|---|---|---|
| Office Tea Talks Short (daily) | `office/next.py`, `office/trends.py`, `office/audience.py`, `movies-explained/lore_video.py` (vertical) | voice (`kural/eleven.py`), listening check, pictures, `depthmove.py`, `mouth`/host, `clarity.py`, `upload.py`, `hookscore.py` |
| Manoj Explains lore Short (daily) | `movies-explained/next_topic.py`, `lore_video.py` | same, plus `localize.py` |
| MCU story and MCU Characters (long) | `movies-explained/next_part.py`, `lore_video.py` (landscape) | same |
| Money Tea Talks (Tue/Fri) | `money/next.py`, `money/build.py` (PIL drawing), `money/mouth.py`, `money/check_voice.py`, `money/subtitles.py` | voice, pictures, clarity, upload; numbers "computed by Python" |
| Tea Break weekly (history) | `teabreak/next.py`, `teabreak/build.py`, `tamil.py`, `tamil_shorts.py`, `playlists.py` | doodle engine (`engine.js`, `doodles*.js`, `render.mjs` in Chromium), `timing.py`, `captions.py`, `short.py`, `music.py`, `score.py`, `sfx.py`, `mix.py`, `textfit.py` |
| Facebook + Instagram mirror (VPS) | `meta/meta.py`, `meta/sync_backlog.py` | YouTube read access, HF dataset |
| Reports (Saturday, Sunday) | prompts calling the YouTube API, `meta.py status` | `upload.access_token` |
| Skill helpers | `.claude/skills/*/` `hookscore.py`, `chapters.py`, `deadair.py`, `title.py`, `retention.py`, `swipe.py` | none |

Shared picture and voice tools: `doodle/imagegen.py`, `pictures_ready.py`, `patch_edit.py`, `voicefx.py`,
`kural/eleven.py`, `kural/check.py`. Work files are kept in the owner's private HF datasets
(`Rggroups/manoj-explains-work`, `Rggroups/office-tea-talks-work`, ...).

Paused projects, about 55 files and 8,600 lines: `kural/` (Super Kural), `manga/` (F-Rank webtoon and anime),
`music/` (songs), `tiktok/` (uploader Worker), plus the examples `00-intro/` and `01-emu-war/`.

## 6. Design

### 6.1 Layout

- One Cargo workspace at `rust/` in this repository, on branch `claude/rust-migration` until each pipeline is
  switched over, then merged into the working branch the jobs use (`claude/youtube-agent-skill-48ifal`).
- Crates:
  - `vidcore`: shared library: config and secrets (environment variables, the same names as today), HTTP with
    per-host key rules, ffmpeg runner (raw audio/video pipes in and out), audio (decode via ffmpeg to f32, loudness,
    EQ, ducking), JSON formats, HF dataset sync, YouTube auth.
  - `doodle`: the whiteboard engine (6.4).
  - `vid`: one command-line program with a subcommand for each job (6.2).
- Build: `cargo build --release`; a static Linux binary (musl) for the cloud runs and the VPS; `cargo clippy`,
  `cargo test` and `cargo audit` on every change.

### 6.2 Python program → `vid` subcommand

| Today | Rust |
|---|---|
| `doodle/clarity.py` | `vid clarity` |
| `doodle/voicefx.py`, `mix.py` | `vid mix` (voice EQ shared in `vidcore`) |
| `doodle/music.py`, `score.py`, `sfx.py` | `vid music`, `vid score`, `vid sfx` |
| `doodle/timing.py`, `kural/check.py`, `money/check_voice.py` | `vid listen` (word timings + listening check) |
| `kural/eleven.py` | `vid voice` (ElevenLabs) |
| `doodle/imagegen.py`, `pictures_ready.py`, `patch_edit.py` | `vid pictures make`, `vid pictures ready`, `vid pictures patch` |
| `doodle/depthmove.py`, `money/mouth.py` | `vid move`, `vid mouth` |
| `doodle/captions.py`, `textfit.py`, `short.py` | `vid captions`, `vid textfit`, `vid short` |
| `doodle/render.mjs` + `engine.js` + `doodles*.js` | `vid render` (6.4) |
| `doodle/upload.py`, `teabreak/playlists.py`, `money/subtitles.py`, `doodle/localize.py` | `vid youtube upload`, `vid youtube playlists`, `vid youtube subtitles`, `vid localize` |
| `*/next.py`, `next_topic.py`, `next_part.py` | `vid next office`, `vid next money`, `vid next teabreak`, `vid next topic`, `vid next part --series ...` |
| `office/trends.py`, `office/audience.py` | `vid office trends`, `vid office audience` |
| `movies-explained/lore_video.py` | `vid lore build` |
| `money/build.py` | `vid money build` |
| (Python numbers in money runs) | `vid calc` (6.7) |
| `teabreak/build.py`, `tamil.py`, `tamil_shorts.py` | `vid teabreak build STEP`, `vid teabreak tamil`, `vid teabreak tamil-shorts` |
| `meta/meta.py`, `sync_backlog.py` | `vid meta check/queue/run/status/backlog` |
| `manga/work_backup.py` and dataset code in skills | `vid work pull/push` |
| skill helpers (`hookscore.py` and the rest) | `vid hook`, `vid chapters`, `vid deadair`, `vid title`, `vid retention`, `vid swipe` |

Each subcommand keeps the same inputs (the same JSON files and folder layouts) and the same outputs, so the skills
change only their command lines.

### 6.3 Library choices (each checked as in section 3 before it is added)

| Need | Today (Python) | Rust choice | Notes |
|---|---|---|---|
| HTTP, JSON | urllib, json | `reqwest` (rustls), `serde_json` | keys attached per host only |
| Audio analysis, loudness | numpy, ffmpeg | `rustfft`, `ebur128`, ffmpeg for decode/encode | clarity numbers must match within 1 point |
| SoundFont music | fluidsynth | `rustysynth` | same .sf2 files, pinned |
| Speech-to-text (listening check, timings) | faster-whisper | `whisper-rs` (whisper.cpp) with the same Whisper size, model pinned by SHA-256 | thresholds re-checked on saved voices (risk 9) |
| Depth for 3D moves | onnxruntime | `ort` with the same Depth Anything V2 Small ONNX file and SHA-256 | |
| Drawing, pictures | PIL, Chromium + rough.js | `tiny-skia`, `image`, `roughr` (Rust port of rough.js) | |
| Tamil and English text | Chromium / PIL with Kavivanar, Patrick Hand | `harfrust` (the HarfBuzz port) shaping whole lines, with the same font files. Changed from `cosmic-text` on 10 Dec 2026, waiting for the owner's OK: the phase 0 test found cosmic-text shapes word by word and moved 15 glyphs before spaces by up to 0.77 px, while harfrust matched HarfBuzz 8.3.0 exactly on all 814 glyphs (ids, clusters, x, y, advances). harfrust only shapes: line wrapping and drawing glyphs are chosen in the phase that draws text | Tamil shaping tested first (risk 9) |
| Video encode | ffmpeg | ffmpeg child process | unchanged |
| Captions | ASS + ffmpeg libass | ASS writer in Rust + ffmpeg | unchanged look |
| Dataset backup | huggingface_hub | Hub HTTP API (download, commit with LFS upload) | only to the owner's private datasets |

### 6.4 The doodle engine without a browser

Today a scheduled run writes a `scenes.js` **program** for each Tea Break video, and Chromium runs it. A Rust
engine cannot run a program written during the run without compiling it, so:

- Each video gets a **`scenes.json`**: a list of scenes, each with timed items that today's engine already knows:
  `draw` (a named doodle from the library, at a place and size), `write` (text with the pen), `pop`, `stamp`,
  `image` (painted in row by row behind the pen, then slow zoom), `sfx`, `punch`, the camera and the end card.
  Times are given as `cue(section, "words")` references, resolved from `timing.json` as today.
- The doodle library (`doodles.js`, `doodles_story.js`) becomes Rust functions looked up by name, drawn with
  `roughr` so the hand-drawn wobble stays.
- `vid render` draws each frame with `tiny-skia` and pipes raw frames into ffmpeg, with the same options as
  `render.mjs` (`--layout landscape|vertical|portrait`, `--stills auto`, `--events`, `--from/--to`).
- The existing examples (`teabreak/example` Pig War, `01-emu-war`, `00-intro`) are converted to `scenes.json` and
  used as test fixtures.
- The Tea Break skill is changed to write `scenes.json` instead of `scenes.js`.

### 6.5 Money Shorts

`money/build.py` draws flat vector scenes with PIL. It becomes `vid money build` drawing the same scene kinds with
`tiny-skia` and `harfrust` (see 6.3), reading the same `spec.json`, keeping the Shorts safe-band check.

### 6.6 Lore, Office and MCU videos

`lore_video.py` (numpy + ffmpeg filter graphs) becomes `vid lore build`, reading the same `shots.json`, for both the
vertical Shorts and the 16:9 long videos.

### 6.7 Numbers in money runs

The money skill says "every number computed by Python in the run". It becomes "every number computed by `vid calc`
in the run": a calculator with finance functions (EMI, compound interest and SIP, credit-card minimum-due month by
month with GST on interest, simple interest) and an expression evaluator, printing JSON the build reads. The run
saves the exact `vid calc` commands next to the numbers, as `numbers.py` is saved today.

### 6.8 How scheduled runs get the program

- A GitHub Actions workflow builds the static `vid` binary for each change on the working branch and attaches it to
  a GitHub release, with its SHA-256.
- A run downloads that binary, checks the SHA-256, and uses it. If the download fails, it runs
  `cargo build --release` instead (slower, still Rust).
- Model files (Whisper, depth) are downloaded at pinned revisions and checked by SHA-256, as today.
- No run installs Python packages.

### 6.9 Secrets

Same environment variable names as today. `vidcore` attaches each key only to its own host (`HF_TOKEN` only to
huggingface.co and only for the owner's Spaces and datasets; YouTube keys only to Google's APIs; ElevenLabs only to
api.elevenlabs.io; Cloudflare only to api.cloudflare.com; Meta only to graph.facebook.com), never prints them, and
redacts them from error messages.

### 6.10 The VPS

`vid meta run` replaces `meta.py run`. The owner installs the static binary on the VPS (copy one file, change one
line in the cron or timer that runs `meta.py`). Until he does, the VPS keeps running the Python `meta.py`; it is the
last Python left and is removed the day he switches.

## 7. Order of work

Each phase ends with a **switch-over check** for the pipelines it finishes:

1. Rebuild a recent video from its saved inputs in the private dataset with the Rust version.
2. Same length within 0.2 s; `vid clarity` CLEAR with numbers within 1 point of the Python run; listening check
   passes on the same voice.
3. Stills side by side with the Python video, for the owner to compare on his phone.
4. Upload as a dry run, with the same title, description, localizations, playlist and schedule fields.
5. The skill and the job prompt are changed to the Rust commands, the owner says OK, the job is turned back on, and
   that pipeline's Python files are deleted.

| Phase | Work | Brings back |
|---|---|---|
| 0 | Workspace, `vidcore` basics, CI with clippy/test/audit, release binary, `vid work pull/push` | |
| 1 | Audio and checks: `clarity`, `mix`, `sfx`, `music`, `score`, `voice`, `listen` | |
| 2 | Pictures and motion: `pictures make/ready/patch`, `move`, `mouth` | |
| 3 | YouTube and scheduling: `youtube upload/playlists/subtitles`, `localize`, every `next`, `office trends/audience`, `hook` | Saturday report |
| 4 | `vid lore build` | Office Short, Manoj Explains lore, MCU story, MCU Characters |
| 5 | `vid calc`, `vid money build` | Money Short |
| 6 | Doodle engine and Tea Break: `render`, `captions`, `textfit`, `short`, `teabreak` | Tea Break weekly |
| 7 | `vid meta`; owner installs it on the VPS | Sunday office check; Python ends on the VPS |
| 8 | Remaining skill helpers: `chapters`, `deadair`, `title`, `retention`, `swipe` | |
| 9 | Paused projects, one at a time, only when the owner restarts one (see below) | |

Phase 9: parts that are plain code (Super Kural's builder, the webtoon lettering and PDF, the TikTok Worker, camera
moves) move like everything else. Parts that need Python-only AI models need a different route, chosen when that
project restarts: a paid web API (ElevenLabs for voice, music and sound; Google Veo through the Gemini API for clips),
a Rust model runner where one exists (for example `candle` for FLUX or Whisper), or dropping that part.

## 8. Testing

- Unit tests for every calculation that decides a pass or fail (clarity bands, loudness, safe band, next slot,
  money numbers against hand-worked examples).
- Golden tests: render fixed frames of the example videos and compare with saved images within a small pixel
  difference.
- Every phase's switch-over check (section 7) on a real saved video.

## 9. Risks

| Risk | What we do |
|---|---|
| Tamil text shapes differently from Chromium | Test Tamil lines from real videos in phase 0, before the engine is built on it |
| `roughr` lines look different from rough.js | Golden frames compared side by side; tune until the owner can't tell |
| whisper.cpp hears differently from faster-whisper | Re-run the listening check on 10 saved voices that passed and set the thresholds so the same ones pass |
| Channels quiet for long | Phases 1–4 first, so the four daily jobs come back first |
| Usage: the move needs many sessions | One phase at a time, each ending in something that works |
| A crate with a known vulnerability | `cargo audit` and the OSV scanner in CI; pinned versions |

## 10. Left to the builder

The exact crate versions after the security check, module layout inside each crate, the JSON shape of
`scenes.json`, how `vid calc` expressions are written, the GitHub Actions details, and test fixtures.

## 11. Questions only the owner can answer (asked when that phase starts)

- Phase 7: installing the Rust program on the VPS, or moving Facebook/Instagram posting into the cloud runs instead.
- Phase 9: for each paused project, whether it comes back at all, and if so which paid service replaces each
  Python-only model.
- Videos already scheduled on YouTube before the pause keep going public; whether to hold any back.
