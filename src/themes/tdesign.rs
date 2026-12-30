//! TDesign tokens mapped onto the foundation shape. Values follow QSkin
//! `src/themes/tdesign/tokens.js`.

use crate::foundation::color::parse_hex;
use crate::foundation::tokens::*;

pub fn light() -> Tokens {
    let mut t = Tokens::neutral_light();
    t.color.bg = parse_hex("#EEEEEE");
    t.color.bg_subtle = parse_hex("#F3F3F3");
    t.color.bg_elevated = parse_hex("#FFFFFF");
    t.color.bg_sunken = parse_hex("#E7E7E7");
    t.color.fg = parse_hex("#E5000000");
    t.color.fg_secondary = parse_hex("#99000000");
    t.color.fg_muted = parse_hex("#66000000");
    t.color.fg_disabled = parse_hex("#42000000");
    t.color.border = parse_hex("#E7E7E7");
    t.color.border_strong = parse_hex("#DCDCDC");
    t.color.divider = parse_hex("#DCDCDC");
    t.color.brand = parse_hex("#0052D9");
    t.color.brand_hover = parse_hex("#366EF4");
    t.color.brand_active = parse_hex("#003CAB");
    t.color.brand_subtle = parse_hex("#F2F3FF");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#2BA471");
    t.color.success_subtle = parse_hex("#E3F9E9");
    t.color.warning = parse_hex("#E37318");
    t.color.warning_subtle = parse_hex("#FFF1E9");
    t.color.danger = parse_hex("#D54941");
    t.color.danger_hover = parse_hex("#F6685D");
    t.color.danger_active = parse_hex("#AD352F");
    t.color.danger_subtle = parse_hex("#FFF0ED");
    t.color.info = parse_hex("#0052D9");
    t.color.info_subtle = parse_hex("#F2F3FF");
    t.color.focus = parse_hex("#0052D9");
    t.color.focus_halo = parse_hex("#D9E1FF");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.60;
    t.color.fill_hover = parse_hex("#F3F3F3");
    t.color.fill_active = parse_hex("#E7E7E7");

    t.radius.sm = 2.0;
    t.radius.md = 3.0;
    t.radius.lg = 6.0;
    t.radius.xl = 9.0;

    t.font.family = "Microsoft YaHei";
    t.font.mono_family = "Consolas";
    t.font.display = 36.0;
    t.font.line_height_body = 1.571;
    t.font.line_height_heading = 1.4;

    t.size = SizeTokens::standard();
    t.size.focus_offset = 0.0;
    t
}

pub fn dark() -> Tokens {
    let mut t = light();
    t.color.bg = parse_hex("#181818");
    t.color.bg_subtle = parse_hex("#2C2C2C");
    t.color.bg_elevated = parse_hex("#242424");
    t.color.bg_sunken = parse_hex("#0F0F0F");
    t.color.fg = parse_hex("#E5FFFFFF");
    t.color.fg_secondary = parse_hex("#99FFFFFF");
    t.color.fg_muted = parse_hex("#66FFFFFF");
    t.color.fg_disabled = parse_hex("#42FFFFFF");
    t.color.border = parse_hex("#383838");
    t.color.border_strong = parse_hex("#5E5E5E");
    t.color.divider = parse_hex("#383838");
    t.color.brand = parse_hex("#2174FF");
    t.color.brand_hover = parse_hex("#478DFF");
    t.color.brand_active = parse_hex("#0957D9");
    t.color.brand_subtle = parse_hex("#062E9A");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#2BA471");
    t.color.success_subtle = parse_hex("#003B23");
    t.color.warning = parse_hex("#E37318");
    t.color.warning_subtle = parse_hex("#3B1700");
    t.color.danger = parse_hex("#FB6E77");
    t.color.danger_hover = parse_hex("#FF9195");
    t.color.danger_active = parse_hex("#E35661");
    t.color.danger_subtle = parse_hex("#730524");
    t.color.info = parse_hex("#2174FF");
    t.color.info_subtle = parse_hex("#062E9A");
    t.color.focus = parse_hex("#478DFF");
    t.color.focus_halo = parse_hex("#1E2C60");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.60;
    t.color.fill_hover = parse_hex("#2C2C2C");
    t.color.fill_active = parse_hex("#383838");
    t
}
