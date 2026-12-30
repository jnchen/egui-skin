use egui::{vec2, FontId, Key, Response, Sense, Ui, Widget};

use crate::contract::slots::ToggleVisual;
use crate::foundation::motion::painted_tokens;

use super::choice::{collect_choices, Choice};
use super::{paint_widget_focus, slots};

/// One radio that selects `value` into `current`. Clicking the selected
/// radio leaves it selected.
pub struct Radio<'a, T> {
    current: &'a mut T,
    value: T,
    text: String,
    enabled: bool,
}

impl<'a, T> Radio<'a, T> {
    pub fn new(current: &'a mut T, value: T, text: impl Into<String>) -> Self {
        Self {
            current,
            value,
            text: text.into(),
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl<T: PartialEq + Clone> Widget for Radio<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let selected = *self.current == self.value;
        let mut response = paint_radio(ui, selected, &self.text, self.enabled);
        if self.enabled && radio_activated(ui, &response) && *self.current != self.value {
            *self.current = self.value.clone();
            response.mark_changed();
        }
        response
    }
}

pub struct RadioGroup<'a, T> {
    value: &'a mut T,
    options: Vec<Choice<T>>,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> RadioGroup<'a, T> {
    /// Bind the current value. Options may be values (`T: Display`) or
    /// `(value, label)` pairs.
    pub fn new(value: &'a mut T, options: impl IntoIterator<Item = impl Into<Choice<T>>>) -> Self {
        Self {
            value,
            options: collect_choices(options),
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let mut changed = false;
        let mut last = None;
        ui.horizontal(|ui| {
            for option in &self.options {
                let selected = *self.value == option.value;
                let mut response = paint_radio(ui, selected, &option.label, self.enabled);
                if self.enabled && radio_activated(ui, &response) && *self.value != option.value {
                    *self.value = option.value.clone();
                    response.mark_changed();
                    changed = true;
                }
                last = Some(response);
            }
        });
        let mut response = last.expect("radio group needs at least one option");
        if changed {
            response.mark_changed();
        }
        response
    }
}

impl<T: PartialEq + Clone> Widget for RadioGroup<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}

fn radio_activated(ui: &Ui, response: &Response) -> bool {
    response.clicked() || (response.has_focus() && ui.input(|i| i.key_pressed(Key::Space)))
}

fn paint_radio(ui: &mut Ui, selected: bool, text: &str, enabled: bool) -> Response {
    let tokens = painted_tokens(ui.ctx());
    let slots = slots(ui);
    let box_size = 16.0;
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            FontId::proportional(tokens.font.sm),
            tokens.color.fg,
        )
    });
    let width = box_size + tokens.space.sm + galley.size().x;
    let height = tokens.size.control_sm.max(box_size + 4.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);
    if enabled {
        response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    let visual = ToggleVisual {
        checked: selected,
        indeterminate: false,
        hovered: response.hovered(),
        enabled,
        focused: response.has_focus(),
    };
    let style = slots.radio_style(&tokens, visual);
    let circle = egui::Rect::from_center_size(
        egui::pos2(rect.left() + box_size / 2.0, rect.center().y),
        vec2(box_size, box_size),
    );
    if ui.is_rect_visible(rect) {
        slots.paint_radio(
            ui,
            &crate::contract::slots::RadioChrome {
                rect,
                circle,
                tokens: &tokens,
                visual,
                style,
                text,
                enabled,
            },
        );
    }
    paint_widget_focus(ui, &response, box_size / 2.0);
    response
}
