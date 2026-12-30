use egui::{pos2, vec2, Color32, Context, Event, PointerButton, Pos2, RawInput, Rect};
use egui_skin::theme::CubicBezier;
use egui_skin::{
    apply_theme, array_move, current_tokens, painted_tokens, set_reduced_motion, Button, Mode,
    NumberFlow, Segmented, ThemeId,
};

fn screen() -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
        predicted_dt: 1.0 / 60.0,
        time: Some(0.0),
        ..Default::default()
    }
}

#[test]
fn theme_curves_are_installed() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    assert_eq!(current_tokens(&ctx).motion.curve, CubicBezier::tdesign());
    apply_theme(&ctx, ThemeId::AntDesign, Mode::Light);
    assert_eq!(current_tokens(&ctx).motion.curve, CubicBezier::ant());
    apply_theme(&ctx, ThemeId::ArcoDesign, Mode::Light);
    assert_eq!(current_tokens(&ctx).motion.curve, CubicBezier::arco());
    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    assert_eq!(current_tokens(&ctx).motion.curve, CubicBezier::shadcn());
}

fn screen_at(time: f64) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
        predicted_dt: 1.0 / 60.0,
        time: Some(time),
        ..Default::default()
    }
}

#[test]
fn current_tokens_stay_exact_during_theme_fade() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let before = current_tokens(&ctx).color.brand;
    let _ = ctx.run(screen_at(0.0), |ctx| {
        let _ = painted_tokens(ctx);
    });
    apply_theme(&ctx, ThemeId::Shadcn, Mode::Light);
    let after = current_tokens(&ctx);
    assert_eq!(after.color.brand, Color32::from_rgb(0x18, 0x18, 0x1B));
    assert_ne!(before, after.color.brand);

    let mut painted_start = after.color.brand;
    let _ = ctx.run(screen_at(0.0), |ctx| {
        painted_start = painted_tokens(ctx).color.brand;
    });
    assert_eq!(
        painted_start, before,
        "first fade frame should still paint the previous brand"
    );

    let mut painted_mid = after.color.brand;
    let _ = ctx.run(screen_at(0.16), |ctx| {
        painted_mid = painted_tokens(ctx).color.brand;
    });
    assert_ne!(painted_mid, before);
    assert_ne!(painted_mid, after.color.brand);
    assert!(
        painted_mid.b() > after.color.brand.b() && painted_mid.b() < before.b(),
        "mid-fade brand blue should sit between TDesign and shadcn, got {}",
        painted_mid.b()
    );

    let mut painted_end = before;
    let _ = ctx.run(screen_at(1.0), |ctx| {
        painted_end = painted_tokens(ctx).color.brand;
    });
    assert_eq!(painted_end, after.color.brand);
}

#[test]
fn sortable_reorder_helper_moves_items() {
    let mut items = vec!["A", "B", "C"];
    array_move(&mut items, 2, 0);
    assert_eq!(items, vec!["C", "A", "B"]);
}

#[test]
fn number_flow_cell_is_tighter_than_the_font_line() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let _ = ctx.run(screen(), |_| {});
    let mut cell_h = 0.0;
    let mut line_h = 0.0;
    let _ = ctx.run(screen_at(0.05), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            cell_h = ui.add(NumberFlow::new(1280.0)).rect.height();
            let font = egui::FontId::monospace(current_tokens(ctx).font.lg);
            line_h = ui.fonts(|f| {
                f.layout_no_wrap("0".into(), font, egui::Color32::WHITE)
                    .size()
                    .y
            });
        });
    });
    assert!(
        cell_h > 8.0 && cell_h + 1.0 < line_h,
        "odometer cell {cell_h} should be the digit ink, tighter than line box {line_h}"
    );
}

#[test]
fn motion_widgets_render() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut value = 42.0;
    let output = ctx.run(screen(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Button::primary("Save").done(true));
            ui.add(NumberFlow::new(value));
            value += 1.0;
        });
    });
    assert!(!output.shapes.is_empty());
    let _ = pos2(0.0, 0.0);
}

fn pointer_event(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

#[test]
fn segmented_click_selects_the_pressed_item() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut seg = "Day";
    let mut rect = Rect::NOTHING;

    let layout = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
        predicted_dt: 1.0 / 60.0,
        time: Some(0.0),
        ..Default::default()
    };
    let _ = ctx.run(layout, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            rect = ui
                .add(Segmented::new(&mut seg, ["Day", "Week", "Month"]))
                .rect;
        });
    });
    assert!(rect.width() > 40.0, "segmented laid out: {rect:?}");

    let click = Pos2::new(rect.right() - 10.0, rect.center().y);
    let press = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
        predicted_dt: 1.0 / 60.0,
        time: Some(1.0 / 60.0),
        events: vec![Event::PointerMoved(click), pointer_event(click, true)],
        ..Default::default()
    };
    let _ = ctx.run(press, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Segmented::new(&mut seg, ["Day", "Week", "Month"]));
        });
    });
    let release = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
        predicted_dt: 1.0 / 60.0,
        time: Some(2.0 / 60.0),
        events: vec![pointer_event(click, false)],
        ..Default::default()
    };
    let _ = ctx.run(release, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(Segmented::new(&mut seg, ["Day", "Week", "Month"]));
        });
    });
    assert_eq!(
        seg, "Month",
        "clicking Month should select the last segment"
    );
}

#[test]
fn segmented_click_works_inside_scroll_area() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    let mut seg = "Day";
    let mut rect = Rect::NOTHING;
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0));

    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("above");
                    rect = ui
                        .add(Segmented::new(&mut seg, ["Day", "Week", "Month"]))
                        .rect;
                });
            });
        },
    );

    let click = Pos2::new(rect.right() - 10.0, rect.center().y);
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(1.0 / 60.0),
            events: vec![Event::PointerMoved(click), pointer_event(click, true)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("above");
                    ui.add(Segmented::new(&mut seg, ["Day", "Week", "Month"]));
                });
            });
        },
    );
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            predicted_dt: 1.0 / 60.0,
            time: Some(2.0 / 60.0),
            events: vec![pointer_event(click, false)],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("above");
                    ui.add(Segmented::new(&mut seg, ["Day", "Week", "Month"]));
                });
            });
        },
    );
    assert_eq!(
        seg, "Month",
        "segmented click inside ScrollArea should select Month"
    );
}

#[test]
fn reduced_motion_flag_is_public() {
    let ctx = Context::default();
    apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
    set_reduced_motion(&ctx, true);
    assert!(egui_skin::reduced_motion(&ctx));
}
