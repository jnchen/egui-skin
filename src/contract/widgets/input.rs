use egui::{vec2, Align, Layout, Response, Sense, TextEdit, Ui, Widget};

use crate::contract::slots::FieldVisual;
use crate::contract::ControlSize;
use crate::foundation::motion::painted_tokens;

use super::{paint_widget_focus, slots};

/// Single-line input. Idle chrome follows the active theme slot; state
/// priority is error > focus > hover > normal.
pub struct Input<'a> {
    text: &'a mut String,
    placeholder: String,
    error: bool,
    enabled: bool,
    clearable: bool,
    prefix: Option<String>,
    suffix: Option<String>,
    size: ControlSize,
    desired_width: Option<f32>,
    password: bool,
}

impl<'a> Input<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            placeholder: String::new(),
            error: false,
            enabled: true,
            clearable: false,
            prefix: None,
            suffix: None,
            size: ControlSize::Md,
            desired_width: None,
            password: false,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(text.into());
        self
    }

    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn desired_width(mut self, w: f32) -> Self {
        self.desired_width = Some(w);
        self
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let height = match self.size {
            ControlSize::Sm => tokens.size.control_sm,
            ControlSize::Md => tokens.size.control_md,
            ControlSize::Lg => tokens.size.control_lg,
        };
        let width = self
            .desired_width
            .unwrap_or_else(|| ui.available_width().clamp(160.0, 280.0));

        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let edit_id = response.id.with("edit");
        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(edit_id));

        let visual = FieldVisual {
            hovered,
            focused,
            enabled: self.enabled,
            error: self.error,
        };
        let paint = slots.field_paint(&tokens, visual);
        let fill = crate::contract::slots::animate_color(
            ui.ctx(),
            response.id.with("fill"),
            paint.fill,
            tokens.motion.fast_secs(),
        );
        let border = crate::contract::slots::animate_color(
            ui.ctx(),
            response.id.with("border"),
            paint.border,
            tokens.motion.fast_secs(),
        );

        if ui.is_rect_visible(rect) {
            slots.paint_field(
                ui.painter(),
                &crate::contract::slots::FieldChrome {
                    rect,
                    tokens: &tokens,
                    paint,
                    fill,
                    border,
                    radius: tokens.radius.md,
                },
            );
        }

        let inner = rect.shrink2(vec2(tokens.space.sm, 2.0));
        let prefix_w = self
            .prefix
            .as_ref()
            .map(|p| measure_width(ui, p, tokens.font.xs) + tokens.space.xs)
            .unwrap_or(0.0);
        let suffix_w = self
            .suffix
            .as_ref()
            .map(|p| measure_width(ui, p, tokens.font.xs) + tokens.space.xs)
            .unwrap_or(0.0);
        let show_clear = self.clearable && self.enabled && !self.text.is_empty();
        let clear_w = if show_clear { 18.0 } else { 0.0 };

        if ui.is_rect_visible(rect) {
            if let Some(prefix) = &self.prefix {
                ui.painter().text(
                    egui::pos2(inner.left(), inner.center().y),
                    egui::Align2::LEFT_CENTER,
                    prefix,
                    egui::FontId::proportional(tokens.font.xs),
                    tokens.color.fg_muted,
                );
            }
            if let Some(suffix) = &self.suffix {
                ui.painter().text(
                    egui::pos2(inner.right(), inner.center().y),
                    egui::Align2::RIGHT_CENTER,
                    suffix,
                    egui::FontId::proportional(tokens.font.xs),
                    tokens.color.fg_muted,
                );
            }
        }

        let edit_rect = egui::Rect::from_min_max(
            egui::pos2(inner.left() + prefix_w, inner.top()),
            egui::pos2(inner.right() - suffix_w - clear_w, inner.bottom()),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(edit_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        if !self.enabled {
            child.disable();
        }

        let mut edit = TextEdit::singleline(self.text)
            .id(edit_id)
            .frame(false)
            .desired_width(edit_rect.width().max(24.0))
            .hint_text(self.placeholder.clone())
            .text_color(if self.enabled {
                tokens.color.fg
            } else {
                tokens.color.fg_disabled
            })
            .font(egui::FontId::proportional(tokens.font.sm));
        if self.password {
            edit = edit.password(true);
        }
        let edit_response = child.add(edit);
        response = response.union(edit_response.clone());

        if show_clear {
            let clear_rect = egui::Rect::from_center_size(
                egui::pos2(inner.right() - suffix_w - clear_w / 2.0, inner.center().y),
                vec2(clear_w, inner.height()),
            );
            let clear = ui.interact(clear_rect, response.id.with("clear"), Sense::click());
            ui.painter().text(
                clear_rect.center(),
                egui::Align2::CENTER_CENTER,
                "×",
                egui::FontId::proportional(tokens.font.md),
                tokens.color.fg_muted,
            );
            if clear.clicked() {
                self.text.clear();
                response.mark_changed();
            }
        }

        paint_widget_focus(ui, &edit_response, tokens.radius.md);
        response
    }
}

impl Widget for Input<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}

fn measure_width(ui: &Ui, text: &str, size: f32) -> f32 {
    ui.fonts(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            egui::FontId::proportional(size),
            egui::Color32::WHITE,
        )
        .size()
        .x
    })
}
