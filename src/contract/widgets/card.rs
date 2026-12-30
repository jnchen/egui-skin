use egui::{Frame, Margin, Response, Ui};

use crate::foundation::motion::painted_tokens;

pub struct Card;

impl Card {
    pub fn show<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> (Response, R) {
        let tokens = painted_tokens(ui.ctx());
        let frame = Frame::NONE
            .fill(tokens.color.bg_elevated)
            .stroke(egui::Stroke::new(1.0_f32, tokens.color.border))
            .corner_radius(crate::contract::slots::radius(tokens.radius.lg))
            .inner_margin(Margin::same(tokens.space.lg.round() as i8));
        let inner = frame.show(ui, add);
        (inner.response, inner.inner)
    }
}
