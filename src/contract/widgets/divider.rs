use egui::{vec2, Response, Sense, Ui, Widget};

use crate::foundation::motion::painted_tokens;

pub struct Divider {
    vertical: bool,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self { vertical: false }
    }

    pub fn vertical() -> Self {
        Self { vertical: true }
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        if self.vertical {
            let (rect, response) =
                ui.allocate_exact_size(vec2(1.0, tokens.size.control_md), Sense::hover());
            ui.painter().vline(
                rect.center().x,
                rect.y_range(),
                egui::Stroke::new(1.0_f32, tokens.color.divider),
            );
            response
        } else {
            let width = ui.available_width();
            let (rect, response) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                egui::Stroke::new(1.0_f32, tokens.color.divider),
            );
            response
        }
    }
}

impl Widget for Divider {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
