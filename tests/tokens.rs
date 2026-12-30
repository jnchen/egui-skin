use egui::Color32;
use egui_skin::{all_themes, Mode, ThemeId};

fn relative_luminance(c: Color32) -> f32 {
    0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32
}

#[test]
fn all_eight_themes_have_complete_tokens() {
    let themes = all_themes();
    assert_eq!(themes.len(), 8);

    let mut seen = Vec::new();
    for (id, mode, tokens) in themes {
        seen.push((id, mode));

        for (name, color) in tokens.color.named_colors() {
            if name == "scrimOpacitySentinel" {
                continue;
            }
            assert!(
                color.a() > 0,
                "{} {} token {name} is fully transparent",
                id.as_str(),
                mode.as_str()
            );
        }

        assert!(tokens.color.scrim_opacity > 0.0 && tokens.color.scrim_opacity <= 1.0);
        assert!(tokens.space.md > tokens.space.sm);
        assert!(tokens.space.lg > tokens.space.md);
        assert!(tokens.radius.md > 0.0);
        assert!(tokens.font.sm >= 12.0);
        assert!(tokens.font.md >= tokens.font.sm);
        assert!(tokens.size.control_md > tokens.size.control_sm);
        assert!(tokens.size.control_lg >= tokens.size.control_md);
        assert!(tokens.size.focus_ring >= 1.0);
        assert!(tokens.motion.fast_ms > 0);
        assert!(tokens.motion.normal_ms >= tokens.motion.fast_ms);
        assert!(!tokens.font.family.is_empty());
    }

    assert!(seen.contains(&(ThemeId::TDesign, Mode::Light)));
    assert!(seen.contains(&(ThemeId::TDesign, Mode::Dark)));
    assert!(seen.contains(&(ThemeId::AntDesign, Mode::Light)));
    assert!(seen.contains(&(ThemeId::AntDesign, Mode::Dark)));
    assert!(seen.contains(&(ThemeId::ArcoDesign, Mode::Light)));
    assert!(seen.contains(&(ThemeId::ArcoDesign, Mode::Dark)));
    assert!(seen.contains(&(ThemeId::Shadcn, Mode::Light)));
    assert!(seen.contains(&(ThemeId::Shadcn, Mode::Dark)));
}

#[test]
fn design_language_signatures() {
    let themes = all_themes();
    let td = themes
        .iter()
        .find(|(id, mode, _)| *id == ThemeId::TDesign && *mode == Mode::Light)
        .unwrap()
        .2;
    assert_eq!(td.radius.md, 3.0, "TDesign buttons use 3px radius");
    assert_eq!(td.color.brand, Color32::from_rgb(0x00, 0x52, 0xD9));

    let ant = themes
        .iter()
        .find(|(id, mode, _)| *id == ThemeId::AntDesign && *mode == Mode::Light)
        .unwrap()
        .2;
    assert_eq!(ant.radius.md, 6.0);
    assert_eq!(ant.color.brand, Color32::from_rgb(0x16, 0x77, 0xFF));

    let arco = themes
        .iter()
        .find(|(id, mode, _)| *id == ThemeId::ArcoDesign && *mode == Mode::Light)
        .unwrap()
        .2;
    assert_eq!(arco.size.control_sm, 28.0);
    assert_eq!(arco.size.control_lg, 36.0);

    let shadcn = themes
        .iter()
        .find(|(id, mode, _)| *id == ThemeId::Shadcn && *mode == Mode::Light)
        .unwrap()
        .2;
    assert_eq!(shadcn.color.brand, Color32::from_rgb(0x18, 0x18, 0x1B));
    assert_eq!(shadcn.font.weight_medium, 500);
    assert_eq!(shadcn.size.control_md, 36.0);
    assert_eq!(shadcn.size.focus_offset, 2.0);

    let shadcn_dark = themes
        .iter()
        .find(|(id, mode, _)| *id == ThemeId::Shadcn && *mode == Mode::Dark)
        .unwrap()
        .2;
    assert_eq!(shadcn_dark.color.brand, Color32::from_rgb(0xFA, 0xFA, 0xFA));
    assert_eq!(
        shadcn_dark.color.on_brand,
        Color32::from_rgb(0x18, 0x18, 0x1B)
    );
}

#[test]
fn divider_is_visible_against_page_background() {
    for (id, mode, tokens) in all_themes() {
        let bg = relative_luminance(tokens.color.bg);
        let div = relative_luminance(tokens.color.divider);
        let delta = (bg - div).abs();
        assert!(
            delta >= 8.0,
            "{} {} divider ΔL={delta} is too close to the page",
            id.as_str(),
            mode.as_str()
        );
    }
}
