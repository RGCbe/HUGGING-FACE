# vid: the Rust video tools

Every project in this repository moves from Python to Rust (owner's decision, 8 Dec 2026; design in
`docs/superpowers/specs/2026-12-08-rust-migration-design.md`). This workspace holds:

- `vidcore`: the shared library (keys, web requests, ffmpeg, Hugging Face datasets, text shaping with harfrust).
- `vid`: one program with a subcommand per job.
- `testserver`: a small HTTP server used only by tests.

## Build and test

```bash
cd rust
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked -p vid
```

Before every push, run `rust/scripts/keyscan.sh`; it must print `keyscan: clean`.

## Commands

| Command | What it does |
|---|---|
| `vid version` | prints the version and the git tree of `rust/` it was built from (`--tree` prints only the tree) |
| `vid work ls --repo R [--prefix P]` | lists the files of the owner's dataset R under P (`SIZE<tab>PATH`) |
| `vid work pull --repo R --dir D [--prefix P] [--include G]...` | downloads R/P into D; LFS files with the same sha256 are skipped; refuses paths that leave D |
| `vid clarity FILE...` | is the voice clear on a phone speaker? Prints `CLEAR` or `UNCLEAR` per file with its speech share, bass share and loudness; exit 1 if any is unclear. Replaces `videos/doodle/clarity.py` |
| `vid sfx EVENTS SECONDS OUT` | the pop, stamp, whoosh and ding effects on one 44.1 kHz mono track, from `render.mjs --events`. Replaces `videos/doodle/sfx.py` |
| `vid mix VOICE MUSIC OUT [--music-gain 0.30] [--lufs -14] [--events E] [--sfx-gain 0.5] [--stings S] [--sting-gain 0.35] [--plain-voice]` | music under a voiceover: voice polish, ducking, pauses before punchlines, effects and stings, AAC out. Replaces `videos/doodle/voicefx.py` and `videos/doodle/mix.py` |
| `vid music OUT SECONDS [--bpm 104] [--seed 1]` | the explainer background loop (plucked bass, marimba, whistle, ticks). Replaces `videos/doodle/music.py` |
| `vid score OUT SECONDS [--events E] [--seed 1] [--sf2 PATH]` | music that follows the story's moods, played on the FluidR3 sound font (apt `fluid-soundfont-gm`), plus `<OUT>_stings.wav` when there are stings. Replaces `videos/doodle/score.py` |
| `vid voice PIECES OUT_DIR --sections 1,3 [--seed 7] [--voice "Manoj kumar T"] [--model eleven_v4] [--stability 0.3] [--similarity 0.9]` | reads pieces in the owner's ElevenLabs voice, acted from their emotion tags, into `OUT_DIR/sec_NN.wav`; the key is `ELEVENLABS_API_KEY` from the environment only. Replaces `videos/kural/eleven.py` |
| `vid work push --repo R --dir D [--prefix P] [--include G]... [--exclude G]... [--message M]` | uploads D to R/P; private datasets only (creates one private if missing); never uploads symlinks, `.git` or `.cache` folders, or key-like file names at any depth (`env.sh`, `.env`, `*.env`, `.netrc`, `*.pem`, `*.key`, `*.p12`, `id_rsa*`, token, credential and client-secret files; full list in `vid/src/work.rs`); stops before any request if a file holds the value of a key in the environment (the rule keys, and every variable whose name holds KEY, TOKEN, SECRET, PASSWORD or CREDENTIAL) |

Patterns work like the Python `allow_patterns`: `*` also matches `/`. Examples used by the skills:

```bash
vid work push --repo Rggroups/manoj-explains-work --dir "$WORK" --prefix "$SLUG"
vid work pull --repo Rggroups/frank-ep01-work --dir ep01 --include 'out/clips/*' --include 'voice/*'
```

## How scheduled runs get the program

GitHub Actions (`.github/workflows/rust.yml`) checks every change to `rust/` (fmt, clippy, tests, `cargo audit`,
OSV scanner) and publishes a static Linux binary to the rolling release `vid-<branch>` (slashes become dashes), with
its `.sha256`. A run gets it with:

```bash
VID=$(rust/scripts/get-vid.sh | tail -1)
"$VID" version
```

The script checks that the download matches the `.sha256` published next to it (this catches a broken download,
not a swapped release, since both files come from the same release) and that the binary reports this checkout's
`rust/` tree id (`vid version --tree`); otherwise it builds from source with `cargo build --release --locked`.

## Checked live (10 Dec 2026, end of phase 0)

- Round trip on the scratch private dataset `Rggroups/rust-work-test`: `env.sh` was skipped, `a.txt` and a 12 MB
  random file (LFS) went up, came back byte for byte, and a second pull kept the LFS file (`up to date 1`). The
  dataset stayed private.
- Read only on real data: `vid work ls` listed 4002 files in `Rggroups/manoj-explains-work`, and pulling the JSON
  files of `mcu-char-06` gave the same sizes as the listing. Nothing was written to the real datasets.
- Nothing comes back to the channels in phase 0: all scheduled jobs stay paused.
