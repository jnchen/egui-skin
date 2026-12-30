use egui_skin::style::{current_slots, FieldVisual};
use egui_skin::{
    all_themes, apply_theme, current_tokens, resolve_field_state, FieldState, ThemeId,
};

#[test]
fn resolver_priority_is_error_focus_hover_normal() {
    assert_eq!(
        resolve_field_state(true, true, true, true),
        FieldState::Error
    );
    assert_eq!(
        resolve_field_state(false, true, true, true),
        FieldState::Focus
    );
    assert_eq!(
        resolve_field_state(false, true, false, true),
        FieldState::Hover
    );
    assert_eq!(
        resolve_field_state(false, true, false, false),
        FieldState::Normal
    );
}

#[test]
fn every_theme_input_slot_honors_error_over_focus_and_hover() {
    let ctx = egui::Context::default();
    for (id, mode, _) in all_themes() {
        apply_theme(&ctx, id, mode);
        let tokens = current_tokens(&ctx);
        let slots = current_slots(&ctx);
        let error = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered: true,
                focused: true,
                enabled: true,
                error: true,
            },
        );
        let focus = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered: true,
                focused: true,
                enabled: true,
                error: false,
            },
        );
        let hover = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered: true,
                focused: false,
                enabled: true,
                error: false,
            },
        );
        let normal = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered: false,
                focused: false,
                enabled: true,
                error: false,
            },
        );

        assert_eq!(error.state, FieldState::Error, "{}", id.as_str());
        assert_eq!(focus.state, FieldState::Focus, "{}", id.as_str());
        assert_eq!(hover.state, FieldState::Hover, "{}", id.as_str());
        assert_eq!(normal.state, FieldState::Normal, "{}", id.as_str());

        assert_eq!(
            error.border,
            tokens.color.danger,
            "{} {} error border must be danger even when focused+hovered",
            id.as_str(),
            mode.as_str()
        );
        assert_ne!(
            error.border,
            focus.border,
            "{} error and focus borders must differ",
            id.as_str()
        );
        let hover_differs = hover.border != normal.border || hover.fill != normal.fill;
        assert!(
            hover_differs,
            "{} {} hover should change fill or border",
            id.as_str(),
            mode.as_str()
        );
    }
}

#[test]
fn shadcn_error_keeps_danger_ring() {
    let ctx = egui::Context::default();
    apply_theme(&ctx, ThemeId::Shadcn, egui_skin::Mode::Light);
    let tokens = current_tokens(&ctx);
    let paint = current_slots(&ctx).field_paint(
        &tokens,
        FieldVisual {
            hovered: true,
            focused: true,
            enabled: true,
            error: true,
        },
    );
    assert_eq!(paint.border, tokens.color.danger);
    let halo = paint.halo.expect("shadcn error shows a ring");
    assert_eq!(halo.0, tokens.color.danger);
}

#[test]
fn arco_light_idle_input_is_sunken_and_brightens_on_focus() {
    fn relative_luminance(c: egui::Color32) -> f32 {
        0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32
    }

    let ctx = egui::Context::default();
    apply_theme(&ctx, ThemeId::ArcoDesign, egui_skin::Mode::Light);
    let tokens = current_tokens(&ctx);
    let slots = current_slots(&ctx);
    let idle = slots.field_paint(
        &tokens,
        FieldVisual {
            hovered: false,
            focused: false,
            enabled: true,
            error: false,
        },
    );
    let focused = slots.field_paint(
        &tokens,
        FieldVisual {
            hovered: false,
            focused: true,
            enabled: true,
            error: false,
        },
    );
    let page = relative_luminance(tokens.color.bg);
    let idle_l = relative_luminance(idle.fill);
    let focus_l = relative_luminance(focused.fill);
    assert!(
        idle_l < page,
        "Arco idle input fill should be darker than the page"
    );
    assert!(
        focus_l > idle_l,
        "Arco input should brighten on focus ({focus_l} vs idle {idle_l})"
    );
}
