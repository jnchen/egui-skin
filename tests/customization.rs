use egui::{vec2, Context, Pos2, RawInput, Rect};
use egui_skin::style::{
    current_slots, focus_visible, install_slot_override, install_slots, install_tokens,
    intent_colors, paint_field, paint_focus_ring, painted_tokens, resolve_field_state, ButtonPaint,
    ButtonVisual, FieldState, FieldVisual, SlotOverride,
};
use egui_skin::{apply_theme, current_tokens, Intent, Mode, ThemeId};

#[test]
fn custom_field_chrome_paints_into_a_caller_rect() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let target = Rect::from_min_size(Pos2::new(40.0, 48.0), vec2(220.0, 32.0));
    let mut painted = Rect::NOTHING;

    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let tokens = painted_tokens(ui.ctx());
                let slots = current_slots(ui.ctx());
                let state = resolve_field_state(false, true, false, true);
                assert_eq!(state, FieldState::Hover);
                let paint = slots.field_paint(
                    &tokens,
                    FieldVisual {
                        hovered: true,
                        focused: false,
                        enabled: true,
                        error: false,
                    },
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(target), |ui| {
                    let (rect, response) =
                        ui.allocate_exact_size(target.size(), egui::Sense::hover());
                    paint_field(ui.painter(), rect, tokens.radius.md, &paint);
                    paint_focus_ring(
                        ui.painter(),
                        rect,
                        tokens.radius.md,
                        &tokens,
                        focus_visible(ui.ctx(), response.has_focus()),
                    );
                    painted = rect;
                });

                let (bg, fg) = intent_colors(&tokens, Intent::Success);
                let chip = Rect::from_min_size(Pos2::new(40.0, 96.0), vec2(64.0, 22.0));
                ui.painter().rect_filled(chip, tokens.radius.sm, bg);
                ui.painter().text(
                    chip.center(),
                    egui::Align2::CENTER_CENTER,
                    "chip",
                    egui::FontId::proportional(tokens.font.xs),
                    fg,
                );
            });
        },
    );

    assert!(!output.shapes.is_empty());
    assert!(
        (painted.width() - target.width()).abs() < 1.0,
        "custom chrome should occupy the caller rectangle, got {painted:?}"
    );
}

fn sample_button() -> ButtonVisual {
    ButtonVisual {
        variant: egui_skin::ButtonVariant::Primary,
        hovered: false,
        pressed: false,
        enabled: true,
        focused: false,
        loading: false,
    }
}

#[test]
fn installed_override_changes_what_widgets_use() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let tokens = current_tokens(&ctx);
    let before = current_slots(&ctx).button_paint(&tokens, sample_button());

    install_slot_override(
        &ctx,
        SlotOverride::new().button_paint(|_base, tokens, _visual| ButtonPaint {
            fill: tokens.color.danger,
            border: tokens.color.danger,
            border_width: 0.0,
            text: tokens.color.on_brand,
            opacity: 1.0,
        }),
    );

    let after = current_slots(&ctx).button_paint(&tokens, sample_button());
    assert_eq!(after.fill, tokens.color.danger);
    assert_ne!(after.fill, before.fill);

    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let kept = current_slots(&ctx).button_paint(&tokens, sample_button());
    assert_eq!(
        kept.fill, tokens.color.danger,
        "apply_theme with the same language and mode must keep the override"
    );
}

#[test]
fn partial_override_leaves_unspecified_decisions_unchanged() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let tokens = current_tokens(&ctx);
    let field_before = current_slots(&ctx).field_paint(
        &tokens,
        FieldVisual {
            hovered: false,
            focused: false,
            enabled: true,
            error: false,
        },
    );
    let weight_before = current_slots(&ctx).button_uses_medium_weight();
    let overlay_before = current_slots(&ctx).overlay_fill(&tokens);

    install_slot_override(
        &ctx,
        SlotOverride::new().button_paint(|base, tokens, visual| {
            let mut paint = base.button_paint(tokens, visual);
            paint.fill = tokens.color.success;
            paint
        }),
    );

    let slots = current_slots(&ctx);
    let button = slots.button_paint(&tokens, sample_button());
    assert_eq!(button.fill, tokens.color.success);
    let field_after = slots.field_paint(
        &tokens,
        FieldVisual {
            hovered: false,
            focused: false,
            enabled: true,
            error: false,
        },
    );
    assert_eq!(field_after.fill, field_before.fill);
    assert_eq!(field_after.border, field_before.border);
    assert_eq!(slots.button_uses_medium_weight(), weight_before);
    assert_eq!(slots.overlay_fill(&tokens), overlay_before);
}

struct AllDangerButtons;

impl egui_skin::StyleSlots for AllDangerButtons {
    fn button_paint(&self, tokens: &egui_skin::Tokens, _visual: ButtonVisual) -> ButtonPaint {
        ButtonPaint {
            fill: tokens.color.danger,
            border: tokens.color.danger,
            border_width: 1.0,
            text: tokens.color.on_brand,
            opacity: 1.0,
        }
    }

    fn field_paint(
        &self,
        tokens: &egui_skin::Tokens,
        visual: FieldVisual,
    ) -> egui_skin::FieldPaint {
        current_slots_fallback(tokens, visual)
    }

    fn checkbox_fill(
        &self,
        tokens: &egui_skin::Tokens,
        _visual: egui_skin::ToggleVisual,
    ) -> (egui::Color32, egui::Color32, f32) {
        (tokens.color.bg, tokens.color.border, 1.0)
    }

    fn radio_style(
        &self,
        tokens: &egui_skin::Tokens,
        _visual: egui_skin::ToggleVisual,
    ) -> egui_skin::style::RadioStyle {
        egui_skin::style::RadioStyle {
            fill: tokens.color.bg,
            border: tokens.color.border,
            border_width: 1.0,
            dot: tokens.color.brand,
            outline_strategy: false,
        }
    }

    fn switch_track(
        &self,
        tokens: &egui_skin::Tokens,
        _visual: egui_skin::ToggleVisual,
    ) -> egui::Color32 {
        tokens.color.brand
    }

    fn tab_indicator(&self, tokens: &egui_skin::Tokens) -> (egui::Color32, f32) {
        (tokens.color.brand, 2.0)
    }

    fn overlay_fill(&self, tokens: &egui_skin::Tokens) -> egui::Color32 {
        tokens.color.bg_elevated
    }

    fn button_uses_medium_weight(&self) -> bool {
        false
    }

    fn radio_dot_size(&self) -> f32 {
        8.0
    }
}

fn current_slots_fallback(
    tokens: &egui_skin::Tokens,
    visual: FieldVisual,
) -> egui_skin::FieldPaint {
    egui_skin::FieldPaint {
        fill: tokens.color.bg_elevated,
        border: tokens.color.border,
        border_width: 1.0,
        halo: None,
        state: resolve_field_state(visual.error, visual.enabled, visual.focused, visual.hovered),
    }
}

#[test]
fn full_slot_install_and_custom_tokens_apply() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    install_slots(&ctx, AllDangerButtons);
    let tokens = current_tokens(&ctx);
    assert_eq!(
        current_slots(&ctx)
            .button_paint(&tokens, sample_button())
            .fill,
        tokens.color.danger
    );

    let mut custom = tokens;
    custom.color.brand = egui::Color32::from_rgb(1, 2, 3);
    install_tokens(&ctx, custom);
    assert_eq!(
        current_tokens(&ctx).color.brand,
        egui::Color32::from_rgb(1, 2, 3)
    );
    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    assert_eq!(
        current_tokens(&ctx).color.brand,
        egui::Color32::from_rgb(1, 2, 3),
        "same theme and mode must keep custom tokens"
    );

    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    assert_ne!(
        current_tokens(&ctx).color.brand,
        egui::Color32::from_rgb(1, 2, 3)
    );
    assert_ne!(
        current_slots(&ctx)
            .button_paint(&current_tokens(&ctx), sample_button())
            .fill,
        current_tokens(&ctx).color.danger
    );
}

#[test]
fn repeated_override_install_does_not_nest() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let calls = Arc::new(AtomicUsize::new(0));

    for frame in 0..40 {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
                time: Some(frame as f64 / 60.0),
                ..Default::default()
            },
            |ctx| {
                apply_theme(ctx, ThemeId::TDesign, Mode::Light);
                let calls = calls.clone();
                install_slot_override(
                    ctx,
                    SlotOverride::new().button_paint(move |base, tokens, visual| {
                        calls.fetch_add(1, Ordering::SeqCst);
                        let mut paint = base.button_paint(tokens, visual);
                        paint.fill = tokens.color.success;
                        paint
                    }),
                );
                install_tokens(ctx, current_tokens(ctx));
            },
        );
    }

    calls.store(0, Ordering::SeqCst);
    let tokens = current_tokens(&ctx);
    let paint = current_slots(&ctx).button_paint(&tokens, sample_button());
    assert_eq!(paint.fill, tokens.color.success);
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "repeated installs must keep a single override layer"
    );

    install_slot_override(
        &ctx,
        SlotOverride::new().field_paint(|base, tokens, visual| {
            let mut paint = base.field_paint(tokens, visual);
            paint.border = tokens.color.brand;
            paint
        }),
    );
    let field = current_slots(&ctx).field_paint(
        &tokens,
        FieldVisual {
            hovered: false,
            focused: false,
            enabled: true,
            error: false,
        },
    );
    assert_eq!(field.border, tokens.color.brand);
    assert_eq!(
        current_slots(&ctx)
            .button_paint(&tokens, sample_button())
            .fill,
        tokens.color.success,
        "a distinct override should compose with the earlier button decision"
    );

    for _ in 0..10 {
        install_slots(&ctx, AllDangerButtons);
    }
    assert_eq!(
        current_slots(&ctx)
            .button_paint(&current_tokens(&ctx), sample_button())
            .fill,
        current_tokens(&ctx).color.danger
    );
}

#[test]
fn paint_override_is_used_by_a_built_in_button() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_install = calls.clone();
    install_slot_override(
        &ctx,
        SlotOverride::new().paint_button(move |base, ui, chrome| {
            calls_for_install.fetch_add(1, Ordering::SeqCst);
            base.paint_button(ui, chrome);
        }),
    );

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add(egui_skin::Button::primary("Save"));
            });
        },
    );
    assert!(
        calls.load(Ordering::SeqCst) > 0,
        "built-in Button must paint through the installed paint override"
    );
}

#[test]
fn field_state_priority_is_public() {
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
