//! Keyboard focus ring (`:focus-visible` semantics).
//!
//! Shown only when focus arrived from the keyboard. Pointer clicks move
//! focus without drawing the ring, matching QSkin `FocusRing.qml`.

use egui::{Color32, Context, Id, Painter, Rect, Stroke, StrokeKind};

use crate::contract::slots::radius as corner_radius;

use super::tokens::Tokens;

fn keyboard_nav_id() -> Id {
    Id::new("egui_skin_keyboard_nav")
}

/// Record whether the last focus-changing input was keyboard or pointer.
///
/// The library calls this from theme application, token reads, and widget
/// painting, so hosts do not need a per-frame hook.
pub fn track_focus_modality(ctx: &Context) {
    // Read input first, then write temp data. Nesting `data_mut` inside
    // `input` deadlocks egui's context lock on the first click or key.
    let (pointer, keyboard) = ctx.input(|i| {
        (
            i.pointer.any_pressed() || i.pointer.any_released(),
            i.key_pressed(egui::Key::Tab)
                || i.key_pressed(egui::Key::ArrowUp)
                || i.key_pressed(egui::Key::ArrowDown)
                || i.key_pressed(egui::Key::ArrowLeft)
                || i.key_pressed(egui::Key::ArrowRight)
                || i.key_pressed(egui::Key::Escape),
        )
    });
    if pointer {
        ctx.data_mut(|d| d.insert_temp(keyboard_nav_id(), false));
    }
    if keyboard {
        ctx.data_mut(|d| d.insert_temp(keyboard_nav_id(), true));
    }
}

pub fn keyboard_nav_active(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(keyboard_nav_id()).unwrap_or(false))
}

/// True when the widget has focus *and* the user is navigating by keyboard.
pub fn focus_visible(ctx: &Context, has_focus: bool) -> bool {
    track_focus_modality(ctx);
    has_focus && keyboard_nav_active(ctx)
}

/// Paint a 2 px ring outside `rect`, offset by the theme's focus tokens.
pub fn paint_focus_ring(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    tokens: &Tokens,
    visible: bool,
) {
    paint_focus_ring_color(painter, rect, radius, tokens, tokens.color.focus, visible);
}

pub fn paint_focus_ring_color(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    tokens: &Tokens,
    color: Color32,
    visible: bool,
) {
    if !visible {
        return;
    }
    let offset = tokens.size.focus_offset;
    let thickness = tokens.size.focus_ring.max(1.0);
    let outer = rect.expand(offset);
    painter.rect_stroke(
        outer,
        corner_radius(radius + offset),
        Stroke::new(thickness, color),
        StrokeKind::Outside,
    );
}
