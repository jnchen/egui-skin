use egui::{vec2, Response, Sense, Ui, Widget};

use crate::foundation::motion::{animate_f32, painted_tokens};

pub struct Progress {
    value: f32,
    width: Option<f32>,
}

impl Progress {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let width = self
            .width
            .unwrap_or_else(|| ui.available_width().min(280.0));
        let height = 8.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let shown = animate_f32(
            ui.ctx(),
            response.id.with("value"),
            self.value,
            tokens.motion.normal_secs(),
        );
        ui.painter()
            .rect_filled(rect, height / 2.0, tokens.color.bg_sunken);
        if shown > 0.0 {
            let fill =
                egui::Rect::from_min_size(rect.min, vec2(rect.width() * shown, rect.height()));
            ui.painter()
                .rect_filled(fill, height / 2.0, tokens.color.brand);
        }
        response
    }
}

impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
