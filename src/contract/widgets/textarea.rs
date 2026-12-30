use egui::{vec2, Response, Sense, TextEdit, Ui, Widget};

use crate::contract::slots::FieldVisual;
use crate::foundation::motion::painted_tokens;

use super::{paint_widget_focus, slots};

pub struct TextArea<'a> {
    text: &'a mut String,
    placeholder: String,
    error: bool,
    enabled: bool,
    rows: usize,
    desired_width: Option<f32>,
}

impl<'a> TextArea<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            placeholder: String::new(),
            error: false,
            enabled: true,
            rows: 4,
            desired_width: None,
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

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(2);
        self
    }

    pub fn desired_width(mut self, w: f32) -> Self {
        self.desired_width = Some(w);
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let width = self
            .desired_width
            .unwrap_or_else(|| ui.available_width().clamp(180.0, 360.0));
        let height = tokens.font.sm * tokens.font.line_height_body * self.rows as f32
            + tokens.space.sm * 2.0;

        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let edit_id = response.id.with("edit");
        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(edit_id));

        let paint = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered,
                focused,
                enabled: self.enabled,
                error: self.error,
            },
        );
        if ui.is_rect_visible(rect) {
            slots.paint_field(
                ui.painter(),
                &crate::contract::slots::FieldChrome {
                    rect,
                    tokens: &tokens,
                    paint,
                    fill: paint.fill,
                    border: paint.border,
                    radius: tokens.radius.md,
                },
            );
        }

        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink(tokens.space.sm))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        if !self.enabled {
            child.disable();
        }
        let edit_response = child.add(
            TextEdit::multiline(self.text)
                .id(edit_id)
                .frame(false)
                .desired_width(f32::INFINITY)
                .desired_rows(self.rows)
                .hint_text(self.placeholder)
                .text_color(if self.enabled {
                    tokens.color.fg
                } else {
                    tokens.color.fg_disabled
                })
                .font(egui::FontId::proportional(tokens.font.sm)),
        );
        response = response.union(edit_response.clone());
        paint_widget_focus(ui, &edit_response, tokens.radius.md);
        response
    }
}

impl Widget for TextArea<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
