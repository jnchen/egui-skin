use egui::{vec2, FontId, Key, Response, Sense, Ui, Widget};

use crate::contract::slots::ToggleVisual;
use crate::foundation::motion::painted_tokens;

use super::{paint_widget_focus, slots};

pub struct Checkbox<'a> {
    checked: &'a mut bool,
    text: String,
    enabled: bool,
    indeterminate: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, text: impl Into<String>) -> Self {
        Self {
            checked,
            text: text.into(),
            enabled: true,
            indeterminate: false,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let box_size = 16.0;
        let galley = ui.fonts(|f| {
            f.layout_no_wrap(
                self.text.clone(),
                FontId::proportional(tokens.font.sm),
                tokens.color.fg,
            )
        });
        let width = box_size + tokens.space.sm + galley.size().x;
        let height = tokens.size.control_sm.max(box_size + 4.0);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);
        if self.enabled {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }

        if self.enabled && (response.clicked() || activate_key(ui, &response)) {
            *self.checked = !*self.checked;
            response.mark_changed();
        }

        let visual = ToggleVisual {
            checked: *self.checked,
            indeterminate: self.indeterminate,
            hovered: response.hovered(),
            enabled: self.enabled,
            focused: response.has_focus(),
        };
        let (fill, border, bw) = slots.checkbox_fill(&tokens, visual);
        let box_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + box_size / 2.0, rect.center().y),
            vec2(box_size, box_size),
        );
        if ui.is_rect_visible(rect) {
            slots.paint_checkbox(
                ui,
                &crate::contract::slots::CheckboxChrome {
                    rect,
                    box_rect,
                    tokens: &tokens,
                    visual,
                    fill,
                    border,
                    border_width: bw,
                    text: &self.text,
                },
            );
        }
        paint_widget_focus(ui, &response, tokens.radius.sm);
        response
    }
}

fn activate_key(ui: &Ui, response: &Response) -> bool {
    response.has_focus() && ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter))
}
