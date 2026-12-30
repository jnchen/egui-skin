use egui::{vec2, Align2, FontId, Id, Key, Response, Sense, Ui, Widget};

use crate::contract::slots::{paint_chevron, FieldVisual};
use crate::contract::ControlSize;
use crate::foundation::motion::{animate_presence, fade_color, painted_tokens};

use super::choice::{collect_choices, index_of, Choice};
use super::{paint_widget_focus, slots};

pub struct Select<'a, T> {
    selected: &'a mut T,
    options: Vec<Choice<T>>,
    enabled: bool,
    size: ControlSize,
    width: Option<f32>,
    placeholder: String,
}

impl<'a, T: PartialEq + Clone> Select<'a, T> {
    /// Bind the selected value. Options may be values (`T: Display`) or
    /// `(value, label)` pairs.
    pub fn new(
        selected: &'a mut T,
        options: impl IntoIterator<Item = impl Into<Choice<T>>>,
    ) -> Self {
        Self {
            selected,
            options: collect_choices(options),
            enabled: true,
            size: ControlSize::Md,
            width: None,
            placeholder: String::new(),
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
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
        let width = self.width.unwrap_or(200.0);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);
        // Overlay areas and outside-click checks use screen coordinates. A
        // sortable row may paint this control through a layer transform, while
        // `rect` stays in that layer's local coordinates.
        let anchor = super::anchor_rect(&response);
        if self.enabled {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }

        let mut selected_index = index_of(&self.options, self.selected);
        let open_id = response.id.with("open");
        let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
        if self.enabled && response.clicked() {
            open = !open;
        }
        if open && ui.input(|i| i.key_pressed(Key::Escape)) {
            open = false;
        }
        if open && self.enabled && !self.options.is_empty() {
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                let next = selected_index
                    .map(|i| (i + 1).min(self.options.len() - 1))
                    .unwrap_or(0);
                *self.selected = self.options[next].value.clone();
                selected_index = Some(next);
                response.mark_changed();
            }
            if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
                let next = selected_index.map(|i| i.saturating_sub(1)).unwrap_or(0);
                *self.selected = self.options[next].value.clone();
                selected_index = Some(next);
                response.mark_changed();
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                open = false;
            }
        }

        let paint = slots.field_paint(
            &tokens,
            FieldVisual {
                hovered: response.hovered(),
                focused: response.has_focus() || open,
                enabled: self.enabled,
                error: false,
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
            let label = selected_index
                .and_then(|i| self.options.get(i))
                .map(|choice| choice.label.clone())
                .unwrap_or(self.placeholder.clone());
            ui.painter().text(
                egui::pos2(rect.left() + tokens.space.sm, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(tokens.font.sm),
                if self.enabled {
                    tokens.color.fg
                } else {
                    tokens.color.fg_disabled
                },
            );
            paint_chevron(
                ui.painter(),
                egui::pos2(rect.right() - 14.0, rect.center().y),
                10.0,
                tokens.color.fg_muted,
                open,
            );
        }

        let presence = animate_presence(
            ui.ctx(),
            response.id.with("presence"),
            open && self.enabled,
            tokens.motion.normal_secs(),
        );
        if presence > 0.01 && self.enabled {
            let popup_id = Id::new(response.id).with("popup");
            let item_h = tokens.size.control_md;
            let popup_h = item_h * self.options.len() as f32 + tokens.space.xs * 2.0;
            let popup_rect = egui::Rect::from_min_size(
                egui::pos2(
                    anchor.left(),
                    anchor.bottom() + 4.0 + (1.0 - presence) * 6.0,
                ),
                vec2(width, popup_h),
            );
            egui::Area::new(popup_id)
                .order(egui::Order::Foreground)
                .fixed_pos(popup_rect.min)
                .show(ui.ctx(), |ui| {
                    let (prect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::hover());
                    slots.paint_overlay(
                        ui.painter(),
                        prect,
                        &tokens,
                        fade_color(slots.overlay_fill(&tokens), presence),
                        fade_color(tokens.color.border, presence),
                        tokens.radius.lg,
                    );
                    for (i, opt) in self.options.iter().enumerate() {
                        let item_rect = egui::Rect::from_min_size(
                            egui::pos2(
                                prect.left() + 4.0,
                                prect.top() + tokens.space.xs + i as f32 * item_h,
                            ),
                            vec2(width - 8.0, item_h),
                        );
                        let item_resp = ui.interact(item_rect, popup_id.with(i), Sense::click());
                        let active = selected_index == Some(i);
                        if item_resp.hovered() || active {
                            ui.painter().rect_filled(
                                item_rect,
                                tokens.radius.sm,
                                fade_color(
                                    if active {
                                        tokens.color.brand_subtle
                                    } else {
                                        tokens.color.bg_subtle
                                    },
                                    presence,
                                ),
                            );
                        }
                        ui.painter().text(
                            egui::pos2(item_rect.left() + 8.0, item_rect.center().y),
                            Align2::LEFT_CENTER,
                            &opt.label,
                            FontId::proportional(tokens.font.sm),
                            fade_color(
                                if active {
                                    tokens.color.brand
                                } else {
                                    tokens.color.fg
                                },
                                presence,
                            ),
                        );
                        if open && item_resp.clicked() {
                            *self.selected = opt.value.clone();
                            open = false;
                            response.mark_changed();
                        }
                    }
                });

            if open && ui.input(|i| i.pointer.any_pressed()) {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if !anchor.contains(pos) && !popup_rect.contains(pos) {
                        open = false;
                    }
                }
            }
        }

        ui.data_mut(|d| d.insert_temp(open_id, open));
        paint_widget_focus(ui, &response, tokens.radius.md);
        response
    }
}

impl<T: PartialEq + Clone> Widget for Select<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
