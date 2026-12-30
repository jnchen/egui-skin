use egui::{pos2, vec2, Color32, Context, Pos2, RawInput, Rect};
use egui_skin::{apply_theme, current_theme_id, current_tokens, Button, Mode, ThemeId};

fn screen() -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
        ..Default::default()
    }
}

#[test]
fn switching_theme_changes_tokens_without_changing_widget_code() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let td = current_tokens(&ctx);
    assert_eq!(current_theme_id(&ctx), ThemeId::TDesign);
    assert_eq!(td.radius.md, 3.0);

    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    let sc = current_tokens(&ctx);
    assert_eq!(current_theme_id(&ctx), ThemeId::Shadcn);
    assert_eq!(sc.radius.md, 6.0);
    assert_ne!(td.color.brand, sc.color.brand);

    apply_theme(&ctx, ThemeId::AntDesign, Mode::Dark);
    assert_eq!(current_theme_id(&ctx), ThemeId::AntDesign);
    assert_eq!(current_tokens(&ctx).color.bg, Color32::from_rgb(0, 0, 0));

    apply_theme(&ctx, ThemeId::ArcoDesign, Mode::Light);
    assert_eq!(current_tokens(&ctx).size.control_sm, 28.0);

    // Same widget constructor, four themes: layout must succeed each time.
    for id in ThemeId::ALL {
        apply_theme(&ctx, id, Mode::Light);
        let output = ctx.run(screen(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(Button::primary("Save"));
                ui.add(Button::new("Cancel"));
            });
        });
        assert!(
            !output.shapes.is_empty(),
            "{} produced no shapes",
            id.as_str()
        );
        let _ = pos2(0.0, 0.0);
    }
}

#[test]
fn light_and_dark_are_distinct_for_every_language() {
    let ctx = Context::default();
    for id in ThemeId::ALL {
        apply_theme(&ctx, id, Mode::Light);
        let light = current_tokens(&ctx);
        apply_theme(&ctx, id, Mode::Dark);
        let dark = current_tokens(&ctx);
        assert_ne!(
            light.color.bg,
            dark.color.bg,
            "{} light/dark page colors must differ",
            id.as_str()
        );
        assert_ne!(light.color.fg, dark.color.fg);
    }
}
