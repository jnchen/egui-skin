//! shadcn/ui (zinc) tokens. Values follow QSkin `src/themes/shadcn/tokens.js`.
//! Signature: near-black primary, medium button weight, 32/36/40 sizes,
//! focus ring with 2 px offset.

use crate::foundation::color::parse_hex;
use crate::foundation::tokens::*;

pub fn light() -> Tokens {
    let mut t = Tokens::neutral_light();
    t.color.bg = parse_hex("#FFFFFF");
    t.color.bg_subtle = parse_hex("#FAFAFA");
    t.color.bg_elevated = parse_hex("#FFFFFF");
    t.color.bg_sunken = parse_hex("#F4F4F5");
    t.color.fg = parse_hex("#09090B");
    t.color.fg_secondary = parse_hex("#52525B");
    t.color.fg_muted = parse_hex("#71717A");
    t.color.fg_disabled = parse_hex("#A1A1AA");
    t.color.border = parse_hex("#E4E4E7");
    t.color.border_strong = parse_hex("#D4D4D8");
    t.color.divider = parse_hex("#E4E4E7");
    t.color.brand = parse_hex("#18181B");
    t.color.brand_hover = parse_hex("#2E2E33");
    t.color.brand_active = parse_hex("#27272A");
    t.color.brand_subtle = parse_hex("#F4F4F5");
    t.color.on_brand = parse_hex("#FAFAFA");
    t.color.success = parse_hex("#16A34A");
    t.color.success_subtle = parse_hex("#DCFCE7");
    t.color.warning = parse_hex("#D97706");
    t.color.warning_subtle = parse_hex("#FEF3C7");
    t.color.danger = parse_hex("#EF4444");
    t.color.danger_hover = parse_hex("#DC2626");
    t.color.danger_active = parse_hex("#B91C1C");
    t.color.danger_subtle = parse_hex("#FEE2E2");
    t.color.info = parse_hex("#18181B");
    t.color.info_subtle = parse_hex("#F4F4F5");
    t.color.focus = parse_hex("#A1A1AA");
    t.color.focus_halo = parse_hex("#A1A1AA");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.50;
    t.color.fill_hover = parse_hex("#F4F4F5");
    t.color.fill_active = parse_hex("#E4E4E7");

    t.radius.sm = 4.0;
    t.radius.md = 6.0;
    t.radius.lg = 8.0;
    t.radius.xl = 12.0;

    t.font.family = "Inter";
    t.font.mono_family = "JetBrains Mono";
    t.font.lg = 18.0;
    t.font.display = 36.0;
    t.font.weight_medium = 500;
    t.font.line_height_body = 1.4286;
    t.font.line_height_heading = 1.2222;

    t.size.control_sm = 32.0;
    t.size.control_md = 36.0;
    t.size.control_lg = 40.0;
    t.size.focus_ring = 2.0;
    t.size.focus_offset = 2.0;
    t
}

pub fn dark() -> Tokens {
    let mut t = light();
    t.color.bg = parse_hex("#09090B");
    t.color.bg_subtle = parse_hex("#18181B");
    t.color.bg_elevated = parse_hex("#09090B");
    t.color.bg_sunken = parse_hex("#27272A");
    t.color.fg = parse_hex("#FAFAFA");
    t.color.fg_secondary = parse_hex("#D4D4D8");
    t.color.fg_muted = parse_hex("#A1A1AA");
    t.color.fg_disabled = parse_hex("#52525B");
    t.color.border = parse_hex("#27272A");
    t.color.border_strong = parse_hex("#3F3F46");
    t.color.divider = parse_hex("#27272A");
    t.color.brand = parse_hex("#FAFAFA");
    t.color.brand_hover = parse_hex("#E4E4E7");
    t.color.brand_active = parse_hex("#D4D4D8");
    t.color.brand_subtle = parse_hex("#27272A");
    t.color.on_brand = parse_hex("#18181B");
    t.color.success = parse_hex("#22C55E");
    t.color.success_subtle = parse_hex("#14532D");
    t.color.warning = parse_hex("#F59E0B");
    t.color.warning_subtle = parse_hex("#451A03");
    t.color.danger = parse_hex("#7F1D1D");
    t.color.danger_hover = parse_hex("#991B1B");
    t.color.danger_active = parse_hex("#B91C1C");
    t.color.danger_subtle = parse_hex("#450A0A");
    t.color.info = parse_hex("#FAFAFA");
    t.color.info_subtle = parse_hex("#27272A");
    t.color.focus = parse_hex("#D4D4D8");
    t.color.focus_halo = parse_hex("#52525B");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.65;
    t.color.fill_hover = parse_hex("#27272A");
    t.color.fill_active = parse_hex("#3F3F46");
    t
}
