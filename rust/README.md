# vid: the Rust video tools

Every project in this repository moves from Python to Rust (owner's decision, 8 Dec 2026; design in
`docs/superpowers/specs/2026-12-08-rust-migration-design.md`). This workspace holds:

- `vidcore`: the shared library (keys, web requests, ffmpeg, Hugging Face datasets, text shaping).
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
