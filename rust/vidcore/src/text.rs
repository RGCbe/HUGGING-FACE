//! Text shaping with harfrust (HarfBuzz's shaping rules in Rust), on whole lines, from font files only.
//!
//! Phase 0 risk check (design section 9): on real on-screen Tamil lines, harfrust on whole lines matched HarfBuzz
//! 8.3.0 exactly; cosmic-text, which shapes word by word, lost the kerning between a glyph and the following space.

use harfrust::{FontRef, ShaperData, UnicodeBuffer};

/// One shaped glyph. `cluster` is the UTF-8 byte offset in the text; `x`, `y` and `advance` are pixels
/// (`x` includes the glyph's own offset; `y` is the offset upwards, as in HarfBuzz).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapedGlyph {
    pub glyph_id: u16,
    pub cluster: usize,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum TextError {
    #[error("the font file could not be read")]
    BadFont,
}

/// Shapes one line of `text` (no wrapping) in the given font at `size_px`.
pub fn shape_line(font: &[u8], size_px: f32, text: &str) -> Result<Vec<ShapedGlyph>, TextError> {
    let font = FontRef::new(font).map_err(|_| TextError::BadFont)?;
    let data = ShaperData::new(&font);
    let shaper = data.shaper(&font).build();
    let upem = shaper.units_per_em();
    if upem <= 0 {
        return Err(TextError::BadFont);
    }
    let scale = size_px / upem as f32;
    let mut buf = UnicodeBuffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    let out = shaper.shape(buf, &[]);
    let mut pen = 0i32;
    Ok(out
        .glyph_infos()
        .iter()
        .zip(out.glyph_positions())
        .map(|(info, pos)| {
            let g = ShapedGlyph {
                glyph_id: info.glyph_id as u16,
                cluster: info.cluster as usize,
                x: (pen + pos.x_offset) as f32 * scale,
                y: pos.y_offset as f32 * scale,
                advance: pos.x_advance as f32 * scale,
            };
            pen += pos.x_advance;
            g
        })
        .collect())
}
