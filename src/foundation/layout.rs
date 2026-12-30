//! Small layout helpers driven by spacing tokens.
#![allow(dead_code)]

use egui::Ui;

use super::theme::current_tokens;

/// Horizontal gap using the active theme's `space.md`.
pub fn gap_md(ui: &mut Ui) {
    let tokens = current_tokens(ui.ctx());
    ui.add_space(tokens.space.md);
}

pub fn gap_sm(ui: &mut Ui) {
    let tokens = current_tokens(ui.ctx());
    ui.add_space(tokens.space.sm);
}

pub fn gap_lg(ui: &mut Ui) {
    let tokens = current_tokens(ui.ctx());
    ui.add_space(tokens.space.lg);
}

/// Control height for `sm` / `md` / `lg`.
pub fn control_height(ui: &Ui, size: crate::contract::ControlSize) -> f32 {
    let tokens = current_tokens(ui.ctx());
    match size {
        crate::contract::ControlSize::Sm => tokens.size.control_sm,
        crate::contract::ControlSize::Md => tokens.size.control_md,
        crate::contract::ControlSize::Lg => tokens.size.control_lg,
    }
}
