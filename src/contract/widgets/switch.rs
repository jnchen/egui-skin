use egui::{vec2, FontId, Key, Response, Sense, Ui, Widget};

use crate::contract::slots::ToggleVisual;
use crate::foundation::motion::{painted_tokens, spring_f32};

use super::{paint_widget_focus, slots};

pub struct Switch<'a> {
    on: &'a mut bool,
    text: String,
    enabled: bool,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self {
            on,
            text: text.into(),
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let track_w = 36.0;
        let track_h = 20.0;
        let galley = ui.fonts(|f| {
            f.layout_no_wrap(
                self.text.clone(),
                FontId::proportional(tokens.font.sm),
                tokens.color.fg,
            )
        });
        let width = if self.text.is_empty() {
            track_w
        } else {
            track_w + tokens.space.sm + galley.size().x
        };
        let height = tokens.size.control_sm.max(track_h + 4.0);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);
        if self.enabled {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if self.enabled
            && (response.clicked()
                || (response.has_focus() && ui.input(|i| i.key_pressed(Key::Space))))
        {
            *self.on = !*self.on;
            response.mark_changed();
        }

        let visual = ToggleVisual {
            checked: *self.on,
            indeterminate: false,
            hovered: response.hovered(),
            enabled: self.enabled,
            focused: response.has_focus(),
        };
        let track_target = slots.switch_track(&tokens, visual);
        let track = crate::contract::slots::animate_color(
            ui.ctx(),
            response.id.with("track"),
            track_target,
            tokens.motion.fast_secs(),
        );
        let t = spring_f32(
            ui.ctx(),
            response.id.with("knob"),
            if *self.on { 1.0 } else { 0.0 },
            tokens.motion.spring_snappy,
        );
        let track_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + track_w / 2.0, rect.center().y),
            vec2(track_w, track_h),
        );
        if ui.is_rect_visible(rect) {
            slots.paint_switch(
                ui,
                &crate::contract::slots::SwitchChrome {
                    rect,
                    track_rect,
                    tokens: &tokens,
                    visual,
                    track,
                    knob_t: t,
                    text: &self.text,
                    enabled: self.enabled,
                    hovered: response.hovered(),
                },
            );
        }
        paint_widget_focus(ui, &response, track_h / 2.0);
        response
    }
}
