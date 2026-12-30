use egui::{vec2, Align2, FontId, Response, Sense, Ui, Widget};

use crate::contract::slots::intent_colors;
use crate::contract::Intent;
use crate::foundation::motion::painted_tokens;

pub struct Alert {
    title: String,
    body: String,
    intent: Intent,
}

impl Alert {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            intent: Intent::Info,
        }
    }

    pub fn intent(mut self, intent: Intent) -> Self {
        self.intent = intent;
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let (bg, accent) = intent_colors(&tokens, self.intent);
        let width = ui.available_width();
        let title_h = tokens.font.sm * tokens.font.line_height_body;
        let body_h = tokens.font.xs * tokens.font.line_height_body;
        let height = title_h + body_h + tokens.space.md * 2.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        ui.painter().rect_filled(rect, tokens.radius.md, bg);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
            0.0,
            accent,
        );
        ui.painter().text(
            egui::pos2(
                rect.left() + tokens.space.md,
                rect.top() + tokens.space.sm + title_h / 2.0,
            ),
            Align2::LEFT_CENTER,
            &self.title,
            FontId::proportional(tokens.font.sm),
            tokens.color.fg,
        );
        ui.painter().text(
            egui::pos2(
                rect.left() + tokens.space.md,
                rect.top() + tokens.space.sm + title_h + body_h / 2.0,
            ),
            Align2::LEFT_CENTER,
            &self.body,
            FontId::proportional(tokens.font.xs),
            tokens.color.fg_secondary,
        );
        response
    }
}

impl Widget for Alert {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
