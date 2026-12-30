//! Typography helpers: heading / body / caption using the active tokens.

use egui::{RichText, Ui, WidgetText};

use super::motion::{entrance, fade_color, painted_tokens};

pub fn heading(ui: &mut Ui, text: impl Into<String>, level: u8) {
    let tokens = painted_tokens(ui.ctx());
    let size = match level {
        1 => tokens.font.display,
        2 => tokens.font.xl,
        3 => tokens.font.lg,
        _ => tokens.font.md,
    };
    ui.label(
        RichText::new(text.into())
            .size(size)
            .color(tokens.color.fg)
            .strong(),
    );
}

/// Heading with a short fade-and-rise on first show. Used sparingly.
pub fn heading_enter(ui: &mut Ui, text: impl Into<String>, level: u8) {
    let text = text.into();
    let tokens = painted_tokens(ui.ctx());
    let size = match level {
        1 => tokens.font.display,
        2 => tokens.font.xl,
        3 => tokens.font.lg,
        _ => tokens.font.md,
    };
    let id = ui.id().with("heading_enter").with(text.as_str());
    let (opacity, dy) = entrance(ui.ctx(), id);
    let color = fade_color(tokens.color.fg, opacity);
    let galley = WidgetText::from(RichText::new(text).size(size).color(color).strong())
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::FontId::proportional(size),
        );
    // Keep layout stable: the rise is painted, not inserted as extra space.
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let painter = ui
        .painter()
        .with_clip_rect(rect.expand2(egui::vec2(0.0, 8.0)));
    painter.galley(rect.min + egui::vec2(0.0, dy), galley, color);
}

pub fn body(ui: &mut Ui, text: impl Into<String>) {
    let tokens = painted_tokens(ui.ctx());
    ui.label(
        RichText::new(text.into())
            .size(tokens.font.sm)
            .color(tokens.color.fg),
    );
}

pub fn caption(ui: &mut Ui, text: impl Into<String>) {
    let tokens = painted_tokens(ui.ctx());
    ui.label(
        RichText::new(text.into())
            .size(tokens.font.xs)
            .color(tokens.color.fg_muted),
    );
}

#[allow(dead_code)]
pub fn secondary(ui: &mut Ui, text: impl Into<String>) {
    let tokens = painted_tokens(ui.ctx());
    ui.label(
        RichText::new(text.into())
            .size(tokens.font.sm)
            .color(tokens.color.fg_secondary),
    );
}
