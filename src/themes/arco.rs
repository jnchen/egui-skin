//! Arco Design tokens. Values follow QSkin `src/themes/arco/tokens.js`.
//! Distinctives: 28/32/36 control scale, gray filled default buttons,
//! gray idle inputs that brighten on focus.

use crate::foundation::color::parse_hex;
use crate::foundation::tokens::*;

pub fn light() -> Tokens {
    let mut t = Tokens::neutral_light();
    t.color.bg = parse_hex("#FFFFFF");
    t.color.bg_subtle = parse_hex("#F7F8FA");
    t.color.bg_elevated = parse_hex("#FFFFFF");
    t.color.bg_sunken = parse_hex("#F2F3F5");
    t.color.fg = parse_hex("#1D2129");
    t.color.fg_secondary = parse_hex("#4E5969");
    t.color.fg_muted = parse_hex("#86909C");
    t.color.fg_disabled = parse_hex("#C9CDD4");
    t.color.border = parse_hex("#E5E6EB");
    t.color.border_strong = parse_hex("#C9CDD4");
    t.color.divider = parse_hex("#E5E6EB");
    t.color.brand = parse_hex("#165DFF");
    t.color.brand_hover = parse_hex("#4080FF");
    t.color.brand_active = parse_hex("#0E42D2");
    t.color.brand_subtle = parse_hex("#E8F3FF");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#00B42A");
    t.color.success_subtle = parse_hex("#E8FFEA");
    t.color.warning = parse_hex("#FF7D00");
    t.color.warning_subtle = parse_hex("#FFF7E8");
    t.color.danger = parse_hex("#F53F3F");
    t.color.danger_hover = parse_hex("#F76560");
    t.color.danger_active = parse_hex("#CB272D");
    t.color.danger_subtle = parse_hex("#FFECE8");
    t.color.info = parse_hex("#165DFF");
    t.color.info_subtle = parse_hex("#E8F3FF");
    t.color.focus = parse_hex("#165DFF");
    t.color.focus_halo = parse_hex("#21165DFF");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.45;
    t.color.fill_hover = parse_hex("#E5E6EB");
    t.color.fill_active = parse_hex("#C9CDD4");

    t.space.xl = 20.0;

    t.radius.sm = 2.0;
    t.radius.md = 4.0;
    t.radius.lg = 8.0;
    t.radius.xl = 16.0;

    t.font.family = "Microsoft YaHei";
    t.font.mono_family = "Consolas";
    t.font.weight_medium = 400;
    t.font.weight_semibold = 500;
    t.font.weight_bold = 600;
    t.font.line_height_body = 1.5714;
    t.font.line_height_heading = 1.5;

    t.size.control_sm = 28.0;
    t.size.control_md = 32.0;
    t.size.control_lg = 36.0;
    t.size.icon_sm = 14.0;
    t.size.icon_md = 16.0;
    t.size.icon_lg = 20.0;
    t.size.focus_offset = 0.0;
    t
}

pub fn dark() -> Tokens {
    let mut t = light();
    t.color.bg = parse_hex("#17171A");
    t.color.bg_subtle = parse_hex("#232324");
    t.color.bg_elevated = parse_hex("#232324");
    t.color.bg_sunken = parse_hex("#2A2A2B");
    t.color.fg = parse_hex("#E6FFFFFF");
    t.color.fg_secondary = parse_hex("#B3FFFFFF");
    t.color.fg_muted = parse_hex("#73FFFFFF");
    t.color.fg_disabled = parse_hex("#4DFFFFFF");
    t.color.border = parse_hex("#333335");
    t.color.border_strong = parse_hex("#48484B");
    t.color.divider = parse_hex("#333335");
    t.color.brand = parse_hex("#3C7EFF");
    t.color.brand_hover = parse_hex("#6AA1FF");
    t.color.brand_active = parse_hex("#2949C9");
    t.color.brand_subtle = parse_hex("#0E2A8C");
    t.color.on_brand = parse_hex("#FFFFFF");
    t.color.success = parse_hex("#00D25B");
    t.color.success_subtle = parse_hex("#004D1C");
    t.color.warning = parse_hex("#FF9A2E");
    t.color.warning_subtle = parse_hex("#4D1B00");
    t.color.danger = parse_hex("#F76964");
    t.color.danger_hover = parse_hex("#F98981");
    t.color.danger_active = parse_hex("#C1272D");
    t.color.danger_subtle = parse_hex("#4D000A");
    t.color.info = parse_hex("#3C7EFF");
    t.color.info_subtle = parse_hex("#0E2A8C");
    t.color.focus = parse_hex("#6AA1FF");
    t.color.focus_halo = parse_hex("#333C7EFF");
    t.color.scrim = parse_hex("#000000");
    t.color.scrim_opacity = 0.60;
    t.color.fill_hover = parse_hex("#333335");
    t.color.fill_active = parse_hex("#48484B");
    t
}
