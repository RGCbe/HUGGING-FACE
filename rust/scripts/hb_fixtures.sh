#!/usr/bin/env bash
# Makes the HarfBuzz reference fixtures for the Tamil shaping test (vidcore/tests/shaping.rs).
# HarfBuzz is what Chromium and PIL-RAQM used for the videos, so its output is the reference.
# Needs hb-shape (apt-get install libharfbuzz-bin) and jq. No Python.
set -euo pipefail
export LC_ALL=C.UTF-8
cd "$(git rev-parse --show-toplevel)"
out=rust/vidcore/tests/fixtures/shaping
hb_version=$(hb-shape --version | head -1)
make_fixture() { # name font
  local name=$1 font=$2 lines='[]'
  while IFS= read -r text || [ -n "$text" ]; do
    [ -z "$text" ] && continue
    glyphs=$(hb-shape --no-glyph-names --utf8-clusters --output-format=json "$font" "$text")
    lines=$(jq -c --arg t "$text" --argjson g "$glyphs" '. + [{text: $t, glyphs: $g}]' <<<"$lines")
  done < "$out/$name.txt"
  jq -n --arg font "$font" --arg v "$hb_version" --argjson lines "$lines" \
    '{font: $font, hb_version: $v, lines: $lines}' > "$out/$name.json"
  echo "$out/$name.json: $(jq '.lines | length' "$out/$name.json") lines"
}
make_fixture muktamalar videos/movies-explained/fonts/MuktaMalar-ExtraBold.ttf
make_fixture kavivanar videos/doodle/fonts/Kavivanar-Regular.ttf
make_fixture patrickhand videos/doodle/fonts/PatrickHand-Regular.ttf
