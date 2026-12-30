//! Compact translucent surface with a hairline rim.
//!
//! egui cannot sample or refract the framebuffer behind a widget, so this is
//! an approximation of a liquid-glass look: translucent fill, a light rim,
//! and a faint top highlight. True background refraction is not reproduced.

use egui::{Color32, Frame, Margin, Response, Stroke, Ui};

use crate::foundation::motion::painted_tokens;

pub struct GlassPanel;

impl GlassPanel {
    pub fn show<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> (Response, R) {
        let tokens = painted_tokens(ui.ctx());
        let fill = Color32::from_rgba_unmultiplied(
            tokens.color.bg_elevated.r(),
            tokens.color.bg_elevated.g(),
            tokens.color.bg_elevated.b(),
            168,
        );
        let rim = Color32::from_rgba_unmultiplied(255, 255, 255, 92);
        let frame = Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, rim))
            .corner_radius(crate::contract::slots::radius(tokens.radius.lg))
            .inner_margin(Margin::same(tokens.space.lg.round() as i8));
        let inner = frame.show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().hline(
                (rect.left() + 8.0)..=(rect.right() - 8.0),
                rect.top() + 1.0,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
            );
            add(ui)
        });
        (inner.response, inner.inner)
    }
}
