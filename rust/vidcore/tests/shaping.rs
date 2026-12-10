//! Risk check from the design (section 9): does Rust lay out Tamil exactly as HarfBuzz did for the videos?
//! Fixtures come from `rust/scripts/hb_fixtures.sh` (hb-shape 8.3.0) on real on-screen lines.

use serde_json::Value;
use vidcore::text::shape_line;

const SIZE: f32 = 64.0;
const TOLERANCE_PX: f32 = 0.5;

fn repo_file(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// unitsPerEm from the font's `head` table: table directory after a 12-byte header, 16-byte records
/// (tag, checksum, offset, length); unitsPerEm is the big-endian u16 at table offset + 18.
fn units_per_em(font: &[u8]) -> f32 {
    let n = u16::from_be_bytes([font[4], font[5]]) as usize;
    for i in 0..n {
        let rec = &font[12 + 16 * i..12 + 16 * (i + 1)];
        if &rec[0..4] == b"head" {
            let off = u32::from_be_bytes([rec[8], rec[9], rec[10], rec[11]]) as usize;
            return u16::from_be_bytes([font[off + 18], font[off + 19]]) as f32;
        }
    }
    panic!("no head table");
}

#[test]
fn tamil_and_english_shape_like_harfbuzz() {
    let mut problems = Vec::new();
    for fixture in ["muktamalar.json", "kavivanar.json", "patrickhand.json"] {
        let fx: Value = serde_json::from_slice(
            &std::fs::read(repo_file(&format!(
                "rust/vidcore/tests/fixtures/shaping/{fixture}"
            )))
            .unwrap(),
        )
        .unwrap();
        let font_path = fx["font"].as_str().unwrap();
        let font = std::fs::read(repo_file(font_path)).unwrap();
        let scale = SIZE / units_per_em(&font);
        for line in fx["lines"].as_array().unwrap() {
            let text = line["text"].as_str().unwrap();
            let want = line["glyphs"].as_array().unwrap();
            let got = shape_line(&font, SIZE, text).unwrap();
            if got.len() != want.len() {
                problems.push(format!(
                    "{font_path}: {text:?}: {} glyphs, HarfBuzz has {}",
                    got.len(),
                    want.len()
                ));
                continue;
            }
            let mut pen = 0.0f32;
            for (i, (g, w)) in got.iter().zip(want).enumerate() {
                let (wg, wcl) = (w["g"].as_u64().unwrap(), w["cl"].as_u64().unwrap());
                let (ax, dx, dy) = (
                    w["ax"].as_f64().unwrap() as f32,
                    w["dx"].as_f64().unwrap() as f32,
                    w["dy"].as_f64().unwrap() as f32,
                );
                let want_x = (pen + dx) * scale;
                let want_y = dy * scale;
                if g.glyph_id as u64 != wg
                    || g.cluster as u64 != wcl
                    || (g.x - want_x).abs() > TOLERANCE_PX
                    || (g.y - want_y).abs() > TOLERANCE_PX
                    || (g.advance - ax * scale).abs() > TOLERANCE_PX
                {
                    problems.push(format!(
                        "{font_path}: {text:?} glyph {i}: got id {} cluster {} x {:.2} y {:.2} advance {:.2}; \
                         HarfBuzz id {wg} cluster {wcl} x {want_x:.2} y {want_y:.2} advance {:.2}",
                        g.glyph_id,
                        g.cluster,
                        g.x,
                        g.y,
                        g.advance,
                        ax * scale
                    ));
                }
                pen += ax;
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} differences:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
