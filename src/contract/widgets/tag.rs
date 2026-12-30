use egui::{vec2, Align2, FontId, Response, Sense, Ui, Widget};

use crate::contract::slots::intent_colors;
use crate::contract::Intent;
use crate::foundation::motion::painted_tokens;

pub struct Tag {
    text: String,
    intent: Intent,
}

impl Tag {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            intent: Intent::Neutral,
        }
    }

    pub fn intent(mut self, intent: Intent) -> Self {
        self.intent = intent;
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let (bg, fg) = intent_colors(&tokens, self.intent);
        let galley = ui.fonts(|f| {
            f.layout_no_wrap(self.text.clone(), FontId::proportional(tokens.font.xs), fg)
        });
        let size = vec2(galley.size().x + tokens.space.md, 22.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_filled(rect, tokens.radius.sm, bg);
        ui.painter().rect_stroke(
            rect,
            tokens.radius.sm,
            egui::Stroke::new(1.0_f32, fg.linear_multiply(0.35)),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            &self.text,
            FontId::proportional(tokens.font.xs),
            fg,
        );
        response
    }
}

impl Widget for Tag {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
