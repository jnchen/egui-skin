use egui::{vec2, Align2, FontId, Response, Sense, Ui, Widget};

use crate::foundation::motion::painted_tokens;

pub struct Kbd {
    text: String,
}

impl Kbd {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let galley = ui.fonts(|f| {
            f.layout_no_wrap(
                self.text.clone(),
                FontId::monospace(tokens.font.xs),
                tokens.color.fg_secondary,
            )
        });
        let size = vec2(galley.size().x + tokens.space.sm, 20.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter()
            .rect_filled(rect, tokens.radius.sm, tokens.color.bg_sunken);
        ui.painter().rect_stroke(
            rect,
            tokens.radius.sm,
            egui::Stroke::new(1.0_f32, tokens.color.border_strong),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            &self.text,
            FontId::monospace(tokens.font.xs),
            tokens.color.fg_secondary,
        );
        response
    }
}

impl Widget for Kbd {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
