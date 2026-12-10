#!/usr/bin/env bash
# Prints (last line of stdout) the absolute path of a `vid` binary built from this checkout's rust/ tree.
# Downloads the branch's released static binary and checks its SHA-256 and source tree; if anything fails,
# builds from source instead (slower, still Rust). Usage: rust/scripts/get-vid.sh [BRANCH]
set -euo pipefail
root=$(git rev-parse --show-toplevel)
branch="${1:-$(git -C "$root" rev-parse --abbrev-ref HEAD)}"
want=$(git -C "$root" rev-parse HEAD:rust)
tag="vid-${branch//\//-}"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/vid/$tag"
url="https://github.com/RGCbe/hugging-face/releases/download/$tag"
asset=vid-x86_64-linux-musl

build() {
  echo "get-vid: building from source ($1)" >&2
  (cd "$root/rust" && cargo build --release --locked -p vid >&2)
  echo "$root/rust/target/release/vid"
}

mkdir -p "$cache"
if ! curl -fsSL --retry 3 -o "$cache/$asset.part" "$url/$asset" \
  || ! curl -fsSL --retry 3 -o "$cache/$asset.sha256" "$url/$asset.sha256"; then
  rm -f "$cache/$asset.part"
  build "download failed"
  exit 0
fi
mv "$cache/$asset.part" "$cache/$asset"
if ! (cd "$cache" && sha256sum -c --quiet "$asset.sha256" >&2); then
  rm -f "$cache/$asset"
  build "SHA-256 did not match"
  exit 0
fi
chmod +x "$cache/$asset"
got=$("$cache/$asset" version --tree 2>/dev/null || true)
if [ "$got" != "$want" ]; then
  build "released binary is for tree ${got:-unknown}, this checkout is $want"
  exit 0
fi
echo "$cache/$asset"
