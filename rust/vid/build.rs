//! Embeds the git tree id of `rust/` so a downloaded binary can be matched to the source it was built from.
use std::path::Path;
use std::process::Command;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let rust_dir = Path::new(&manifest).join("..");
    let tree = Command::new("git")
        .args(["rev-parse", "HEAD:rust"])
        .current_dir(&rust_dir)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=VID_SOURCE_TREE={tree}");
    for f in ["../../.git/HEAD", "../../.git/index"] {
        if Path::new(&manifest).join(f).exists() {
            println!("cargo:rerun-if-changed={f}");
        }
    }
}
