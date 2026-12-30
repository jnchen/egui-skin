//! Copy-to-clipboard button with a short confirmation state.

use egui::{Response, Ui, Widget};

use crate::contract::Button;
use crate::foundation::motion::painted_tokens;

pub struct CopyButton {
    value: String,
    idle: String,
    done: String,
}

impl CopyButton {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            idle: "复制".into(),
            done: "已复制".into(),
        }
    }

    pub fn labels(mut self, idle: impl Into<String>, done: impl Into<String>) -> Self {
        self.idle = idle.into();
        self.done = done.into();
        self
    }
}

impl Widget for CopyButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let id = ui.id().with("copy").with(self.value.as_str());
        let now = ui.input(|i| i.time);
        let until = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or(0.0);
        let confirmed = now < until;
        if confirmed {
            ui.ctx().request_repaint();
        }
        let label = if confirmed {
            self.done.clone()
        } else {
            self.idle.clone()
        };
        let mut response = ui.add(
            Button::new(label)
                .done(confirmed)
                .min_width(tokens.size.control_md * 2.4),
        );
        if response.clicked() {
            ui.ctx().copy_text(self.value);
            ui.data_mut(|d| d.insert_temp(id, now + 1.6));
            response.mark_changed();
        }
        response
    }
}
