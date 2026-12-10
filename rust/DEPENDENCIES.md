# Dependencies and their security check

Owner's rule (CLAUDE.md, 22 Nov 2026): "Always check for security". Every direct dependency gets a row before it is
added. Versions are pinned in `Cargo.lock`, and every build uses `--locked`.

How each column is checked:
- **build script**: read `build.rs` of the crate (and of new transitive crates that have one) in `~/.cargo/registry/src`.
- **network / telemetry**: what the crate itself sends where; none of these crates has telemetry.
- **cargo audit + OSV**: `cargo audit` (RustSec database) and `osv-scanner scan source -L Cargo.lock` over the whole lock.
- **NVD**: search https://nvd.nist.gov for the crate name; compare affected versions with the locked one.

| crate | version | used for | build script | network / telemetry | risky defaults | cargo audit + OSV | NVD search | security policy |
|---|---|---|---|---|---|---|---|---|
| clap (+ clap_builder, clap_derive, clap_lex, anstream family) | 4.6.10 | command line of `vid` | none in clap; transitive `proc-macro2` and `quote` run `rustc --version` / compile probes only | none | none | 10 Dec 2026: no findings | 10 Dec 2026: NVD API "rust clap": 0 results | none found (no SECURITY.md in the crate or at the repo root); RustSec covers it |

## Tools used for the check

- `cargo-audit` 0.23.0, installed with `cargo install cargo-audit --locked`.
- `osv-scanner` 2.7.1, built with `go install github.com/google/osv-scanner/v2/cmd/osv-scanner@v2.7.1` (module checksums
  verified by sum.golang.org); GitHub release downloads are blocked in the cloud sessions.

## Not checked

- Transitive crates without a build script were not read line by line; they are covered only by `cargo audit` and OSV.
