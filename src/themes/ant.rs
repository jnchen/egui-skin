//! Ant Design v5 tokens mapped onto the foundation shape. Values follow
//! QSkin `src/themes/ant/tokens.js`.

use crate::foundation::color::parse_hex;
use crate::foundation::tokens::*;

pub fn light() -> Tokens {
    let mut t = Tokens::neutral_light();
    t.color.bg = parse_hex("#F5F5F5");
    t.color.bg_subtle = parse_hex("#FAFAFA");
    t.color.bg_elevated = parse_hex("#FFFFFF");
    t.color.bg_sunken = parse_hex("#F0F0F0");
    t.color.fg = parse_hex("#E0000000");
    t.color.fg_secondary = parse_hex("#A6000000");
    t.color.fg_muted = parse_hex("#73000000");
    t.color.fg_disabled = parse_hex("#40000000");
    t.color.border = parse_hex("#F0F0F0");
    t.color.border_strong = parse_hex("#D9D9D9");
    t.color.divider = parse_hex("#D9D9D9");
    t.color.brand = parse_hex("#1677FF");
    t.color.brand_hover = parse_hex("#4096FF");
    t.color.brand_active = parse_hex("#0958D9");
    t.color.brand_subtle = parse_hex("#E6F4FF");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#52C41A");
    t.color.success_subtle = parse_hex("#F6FFED");
    t.color.warning = parse_hex("#FAAD14");
    t.color.warning_subtle = parse_hex("#FFFBE6");
    t.color.danger = parse_hex("#FF4D4F");
    t.color.danger_hover = parse_hex("#FF7875");
    t.color.danger_active = parse_hex("#D9363E");
    t.color.danger_subtle = parse_hex("#FFF1F0");
    t.color.info = parse_hex("#1677FF");
    t.color.info_subtle = parse_hex("#E6F4FF");
    t.color.focus = parse_hex("#1677FF");
    t.color.focus_halo = parse_hex("#1A0591FF");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.45;
    t.color.fill_hover = parse_hex("#FAFAFA");
    t.color.fill_active = parse_hex("#F0F0F0");

    t.radius.sm = 4.0;
    t.radius.md = 6.0;
    t.radius.lg = 8.0;
    t.radius.xl = 12.0;

    t.font.family = "Microsoft YaHei";
    t.font.mono_family = "Consolas";
    t.font.display = 38.0;
    t.font.line_height_body = 1.5714;
    t.font.line_height_heading = 1.2105;

    t.size = SizeTokens::standard();
    t.size.focus_offset = 0.0;
    t
}

pub fn dark() -> Tokens {
    let mut t = light();
    t.color.bg = parse_hex("#000000");
    t.color.bg_subtle = parse_hex("#141414");
    t.color.bg_elevated = parse_hex("#141414");
    t.color.bg_sunken = parse_hex("#1D1D1D");
    t.color.fg = parse_hex("#D9FFFFFF");
    t.color.fg_secondary = parse_hex("#A6FFFFFF");
    t.color.fg_muted = parse_hex("#73FFFFFF");
    t.color.fg_disabled = parse_hex("#40FFFFFF");
    t.color.border = parse_hex("#2B2B2B");
    t.color.border_strong = parse_hex("#424242");
    t.color.divider = parse_hex("#2B2B2B");
    t.color.brand = parse_hex("#1668DC");
    t.color.brand_hover = parse_hex("#3C89E8");
    t.color.brand_active = parse_hex("#1554AD");
    t.color.brand_subtle = parse_hex("#111A2C");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#49AA19");
    t.color.success_subtle = parse_hex("#10231B");
    t.color.warning = parse_hex("#D89614");
    t.color.warning_subtle = parse_hex("#2B2111");
    t.color.danger = parse_hex("#DC4446");
    t.color.danger_hover = parse_hex("#E76E70");
    t.color.danger_active = parse_hex("#B33B3E");
    t.color.danger_subtle = parse_hex("#2C1618");
    t.color.info = parse_hex("#1668DC");
    t.color.info_subtle = parse_hex("#111A2C");
    t.color.focus = parse_hex("#3C89E8");
    t.color.focus_halo = parse_hex("#261A3A5E");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.60;
    t.color.fill_hover = parse_hex("#1D1D1D");
    t.color.fill_active = parse_hex("#2B2B2B");
    t
}
