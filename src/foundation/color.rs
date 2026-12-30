//! Color parsing and luminance helpers.
//!
//! QSkin stores colors as CSS-like hex strings. Qt uses `#AARRGGBB`;
//! the 6-digit form is `#RRGGBB`. This module accepts both.

use egui::Color32;

/// Parse `#RRGGBB` or `#AARRGGBB` (QSkin / Qt order).
pub fn parse_hex(s: &str) -> Color32 {
    let s = s.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(255);
            Color32::from_rgb(r, g, b)
        }
        8 => {
            let a = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
            let r = u8::from_str_radix(&s[2..4], 16).unwrap_or(255);
            let g = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[6..8], 16).unwrap_or(255);
            Color32::from_rgba_unmultiplied(r, g, b, a)
        }
        _ => Color32::from_rgb(255, 0, 255),
    }
}

/// Relative luminance on 0..255, Rec. 709 weights. Used by the sunken-input
/// tests: idle fill must sit darker than the page on light surfaces.
#[allow(dead_code)]
pub fn relative_luminance(c: Color32) -> f32 {
    0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32
}

/// Composite a possibly-translucent color over an opaque background.
pub fn composite_over(fg: Color32, bg: Color32) -> Color32 {
    let a = fg.a() as f32 / 255.0;
    let inv = 1.0 - a;
    Color32::from_rgb(
        (fg.r() as f32 * a + bg.r() as f32 * inv).round() as u8,
        (fg.g() as f32 * a + bg.g() as f32 * inv).round() as u8,
        (fg.b() as f32 * a + bg.b() as f32 * inv).round() as u8,
    )
}

/// Linear interpolation in unmultiplied sRGBA, `t` in 0..=1.
pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rrggbb_and_aarrggbb() {
        assert_eq!(parse_hex("#0052D9"), Color32::from_rgb(0x00, 0x52, 0xD9));
        let c = parse_hex("#E5000000");
        assert_eq!(c.a(), 0xE5);
        assert_eq!(c.r(), 0);
    }
}
