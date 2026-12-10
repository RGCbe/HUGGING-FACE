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
| reqwest (+ hyper 1.13.1, hyper-util, hyper-rustls, tokio 1.54.1, url 2.5.9) | 0.13.5, features `blocking`, `rustls`, `system-proxy` | web requests | none in reqwest/hyper/tokio; `httparse`, `libc`, `rustls` run rustc probes only | sends only what `vidcore::http` gives it; honours `HTTPS_PROXY`/`NO_PROXY`; no telemetry | automatic redirects turned off by `vidcore::http` (keys re-checked per hop) | 10 Dec 2026: no findings | 10 Dec 2026: "rust reqwest" 2 results, neither about reqwest (object_store, rmcp); "rust hyper" 8, all old hyper versions or other crates | hyper: SECURITY.md; reqwest: none found at the repo root |
| rustls (+ rustls-webpki, rustls-platform-verifier, rustls-native-certs) | 0.23.48 / webpki 0.103.17 / verifier 0.7.1 | TLS, trusting the system store and `SSL_CERT_FILE` | `rustls` build.rs probes rustc only | none | none | 10 Dec 2026: no findings | 10 Dec 2026: 13 results; every rustls/webpki CVE is fixed at or below the locked versions (latest fixes: rustls 0.23.46, webpki 0.103.12); one is a different fork (Privasys) | rustls: SECURITY.md |
| aws-lc-rs / aws-lc-sys (crypto under rustls) | 1.19.0 / 0.47.0 (AWS-LC 5.12.0) | TLS crypto | aws-lc-sys `builder/` compiles bundled C with cc/cmake, runs rustc and the compiler; no downloads (checked for download/curl/http code) | none | none | 10 Dec 2026: no findings (OSV: none for aws-lc-sys 0.47.0) | 10 Dec 2026: 5 AWS-LC CVEs; CRL bug fixed in 1.71.0, CBC/ECB padding bug fixed in 5.7.0; PKCS7 and AES-CCM ones are in APIs rustls does not use; bundled version 5.12.0 is newer | not found at the repo root paths tried |
| thiserror | 2.0.21 | error types | build.rs probes rustc only | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust thiserror" 0 | none found |
| memchr | 2.8.4 | finding key values in files (`memmem`) | none | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust memchr" 0 | none found |
| serde (+ serde_core, serde_derive) | 1.0.230 | reading and writing JSON shapes | build.rs probes rustc only | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust serde" 2 results, both other crates (serde_cbor, serde-json-wasm) | none found |
| serde_json (+ zmij) | 1.0.157 | JSON | serde_json build.rs sets cfgs only; zmij probes rustc | none | none | 10 Dec 2026: no findings | 10 Dec 2026: covered by "rust serde" (no serde_json CVE) | none found |
| tempfile (+ getrandom, rustix) | 3.27.0 | temporary folders in tests; at run time also by `vid mix` (its effects track, removed afterwards) | getrandom build.rs sets cfgs; rustix probes rustc | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust tempfile" 0 | none found |
| sha2 (+ digest, block-buffer, crypto-common, hybrid-array, typenum, cpufeatures) | 0.11.3 | sha256 of upload and download files | cpufeatures build.rs probes rustc only | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust sha2" 2 results; sha2 bug only in 0.9.7, the other is RustDesk | none found |
| base64 | 0.23.1 | file content in Hub commits and preupload samples | none | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust base64" 4 results; base64 bug only <= 0.5.1, others are other projects | none found |
| globset (+ aho-corasick, bstr, regex-automata, regex-syntax, log) | 0.4.22 | `--include`/`--exclude` patterns in `vid work` | none | none | none | 10 Dec 2026: no findings | 10 Dec 2026: "rust globset" 0; "rust regex" 3: CVE-2022-24713 is regex < 1.5.5 (locked regex-automata 0.4.19 / regex-syntax 0.8.12 are newer), the other two are Oniguruma (C) | none found |
| harfrust (+ read-fonts, font-types, bytemuck, smallvec, core_maths, libm) | 0.5.2 | Tamil and English text shaping (whole lines) | libm build.rs sets cfgs; none in harfrust/read-fonts | none | none; only our pinned font files are shaped | 10 Dec 2026: no findings | 10 Dec 2026: "harfrust" 0, "read-fonts" 0; "harfbuzz" 14, all in the C library (null pointers, the experimental WebAssembly shaper) or in Pango/Perl bindings, not this Rust port | harfrust is in the HarfBuzz GitHub org; no SECURITY.md found. Note: 183 `unsafe` occurrences in its source |
| rustfft (+ num-complex 0.4.6, num-traits 0.2.19, num-integer 0.1.47, primal-check 0.3.4, strength_reduce 0.2.4, transpose 0.2.3, autocfg 1.5.1 at build time) | 6.4.1 | the spectrum in `vid clarity` | none in rustfft, num-complex, num-integer, primal-check, strength_reduce, transpose; num-traits build.rs runs autocfg, which compiles one rustc probe (`1f64.total_cmp`) | none (no network, process or file code in any of them) | none | 10 Dec 2026: no findings (215 crates) | 10 Dec 2026: "rustfft", "num-complex", "num-traits", "num-integer", "strength_reduce", "primal-check" 0 each; "transpose" 7, one about this crate: CVE-2023-53156, integer overflow in transpose before 0.2.3 (locked 0.2.3 has the fix); the other six are curl, TensorFlow, Android, Linux | none found (no SECURITY.md at the RustFFT repo root or in .github). Note: about 1,400 `unsafe` occurrences in rustfft (its SIMD code) |
| rustysynth | 1.3.8 (MIT) | playing `vid score`'s MIDI on the FluidR3 sound font | none; no dependencies at all | none: it reads only the sound font and MIDI bytes it is given (`File::open` appears only in its own tests) | none | 10 Dec 2026: no findings (216 crates) | 10 Dec 2026: "rustysynth" 0 | none found (no SECURITY.md on its main or master branch). Note: 2 `unsafe` blocks (reading sample bytes), both bounds-checked before use |
| fluid-soundfont-gm (apt package, not a crate) | 3.1-5.3 (MIT), FluidR3_GM.sf2 sha256 `74594e8f…bc1cb0` | the instrument sounds for `vid score` | postinst/prerm only register the file with `update-alternatives`; no downloads, no services | none (a data file) | none | n/a | 10 Dec 2026: "fluid-soundfont" 0, "FluidR3" 0 | n/a; apt checks the package signature |
| testserver (ours, dev only) | path | canned HTTP replies in tests | none | listens on 127.0.0.1/localhost random port during tests only | none | n/a | n/a | n/a |

## Tools used for the check

- `cargo-audit` 0.23.0, installed with `cargo install cargo-audit --locked`.
- `osv-scanner` 2.7.1, built with `go install github.com/google/osv-scanner/v2/cmd/osv-scanner@v2.7.1` (module checksums
  verified by sum.golang.org); GitHub release downloads are blocked in the cloud sessions.

## Not checked

- Transitive crates without a build script were not read line by line; they are covered only by `cargo audit` and OSV.
- NVD was searched for the direct dependencies and the crate families named in the table, not for every one of the
  207 crates in `Cargo.lock`.
- `unsafe` code (in harfrust, aws-lc-rs, tokio and others) was not reviewed.
- Security policies were looked up only for the direct dependencies.
- The `cargo-audit` and `osv-scanner` that CI builds in each run were not themselves checked beyond pinning their
  versions (`--locked` for cargo-audit; Go module checksums for osv-scanner).

## Last full check

10 Dec 2026, end of phase 1a: `cargo audit` (advisory database fetched that day) found 0 vulnerabilities in 216
crates; `osv-scanner scan source -L Cargo.lock` found no issues; the NVD lists no CVE for rustfft, rustysynth or
num-complex. The same two checks run in CI on every change to `rust/`.

(End of phase 0, same day: 0 vulnerabilities in 207 crates, no OSV issues.)
