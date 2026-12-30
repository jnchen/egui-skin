use egui::{vec2, FontId, Key, Response, Sense, Ui, Widget, WidgetText};

use crate::contract::slots::{control_padding, ButtonVisual};
use crate::contract::{ButtonVariant, ControlSize};
use crate::foundation::motion::{animate_f32, painted_tokens, spring_f32};

use super::{paint_widget_focus, slots};

/// Contract-layer button. Variant and size are semantic; appearance comes
/// from the active theme slots.
pub struct Button {
    text: String,
    variant: ButtonVariant,
    size: ControlSize,
    enabled: bool,
    loading: bool,
    done: bool,
    min_width: Option<f32>,
}

impl Button {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: ButtonVariant::Default,
            size: ControlSize::Md,
            enabled: true,
            loading: false,
            done: false,
            min_width: None,
        }
    }

    pub fn primary(text: impl Into<String>) -> Self {
        Self::new(text).variant(ButtonVariant::Primary)
    }

    pub fn danger(text: impl Into<String>) -> Self {
        Self::new(text).variant(ButtonVariant::Danger)
    }

    pub fn ghost(text: impl Into<String>) -> Self {
        Self::new(text).variant(ButtonVariant::Ghost)
    }

    pub fn text_variant(text: impl Into<String>) -> Self {
        Self::new(text).variant(ButtonVariant::Text)
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Show a check mark after an async action finishes.
    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = Some(w);
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let height = match self.size {
            ControlSize::Sm => tokens.size.control_sm,
            ControlSize::Md => tokens.size.control_md,
            ControlSize::Lg => tokens.size.control_lg,
        };
        let font_size = match self.size {
            ControlSize::Sm => tokens.font.xs,
            ControlSize::Lg => tokens.font.md,
            ControlSize::Md => tokens.font.sm,
        };
        let pad = control_padding(&tokens, self.size);
        let galley = WidgetText::from(self.text.clone()).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            FontId::proportional(font_size),
        );
        let leading = self.loading || self.done;
        let mut width = galley.size().x + pad.x * 2.0;
        if leading {
            width += tokens.size.icon_sm + tokens.space.xs;
        }
        if let Some(min) = self.min_width {
            width = width.max(min);
        }
        width = width.max(height);

        let sense = if self.enabled && !self.loading {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);
        if self.enabled && !self.loading {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }

        let pressed = response.is_pointer_button_down_on();
        let visual = ButtonVisual {
            variant: self.variant,
            hovered: response.hovered(),
            pressed,
            enabled: self.enabled,
            focused: response.has_focus(),
            loading: self.loading,
        };
        let paint = slots.button_paint(&tokens, visual);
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
        let scale = spring_f32(
            ui.ctx(),
            response.id.with("press"),
            if pressed && self.enabled && !self.loading {
                0.96
            } else {
                1.0
            },
            tokens.motion.spring_snappy,
        );
        let done_t = spring_f32(
            ui.ctx(),
            response.id.with("done"),
            if self.done && !self.loading { 1.0 } else { 0.0 },
            tokens.motion.spring,
        );
        let load_t = animate_f32(
            ui.ctx(),
            response.id.with("load"),
            if self.loading { 1.0 } else { 0.0 },
            tokens.motion.fast_secs(),
        );

        if ui.is_rect_visible(rect) {
            let paint_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);
            slots.paint_button(
                ui,
                &crate::contract::slots::ButtonChrome {
                    rect,
                    paint_rect,
                    tokens: &tokens,
                    visual,
                    paint,
                    fill,
                    border,
                    text: &self.text,
                    font_size,
                    load_t,
                    done_t,
                    pad_x: pad.x,
                },
            );
        }

        if self.enabled && !self.loading && response.has_focus() {
            let activate = ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space));
            if activate {
                response.mark_changed();
            }
        }

        paint_widget_focus(ui, &response, tokens.radius.md);
        response
    }
}
