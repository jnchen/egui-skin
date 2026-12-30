use egui::{vec2, Align2, FontId, Response, Sense, Ui, Widget};

use crate::foundation::motion::{painted_tokens, spring_rect};

use super::choice::{collect_choices, index_of, Choice};
use super::slots;

pub struct Tabs<'a, T> {
    selected: &'a mut T,
    options: Vec<Choice<T>>,
}

impl<'a, T: PartialEq + Clone> Tabs<'a, T> {
    /// Bind the selected value. Options may be values (`T: Display`) or
    /// `(value, label)` pairs.
    pub fn new(
        selected: &'a mut T,
        options: impl IntoIterator<Item = impl Into<Choice<T>>>,
    ) -> Self {
        Self {
            selected,
            options: collect_choices(options),
        }
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let (color, thickness) = slots.tab_indicator(&tokens);
        let mut last = None;
        let mut selected_rect = None;
        let labels: Vec<&str> = self.options.iter().map(|o| o.label.as_str()).collect();
        let bar_id = ui.id().with("egui_skin_tabs").with(labels.join("|"));
        let selected_index = index_of(&self.options, self.selected);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = tokens.space.lg;
            for (i, option) in self.options.iter().enumerate() {
                let galley = ui.fonts(|f| {
                    f.layout_no_wrap(
                        option.label.clone(),
                        FontId::proportional(tokens.font.sm),
                        tokens.color.fg,
                    )
                });
                let size = vec2(galley.size().x, tokens.size.control_md);
                let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
                response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked() {
                    *self.selected = option.value.clone();
                    response.mark_changed();
                }
                let active = selected_index == Some(i) || *self.selected == option.value;
                let text_color = if active {
                    tokens.color.brand
                } else if response.hovered() {
                    tokens.color.fg
                } else {
                    tokens.color.fg_secondary
                };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &option.label,
                    FontId::proportional(tokens.font.sm),
                    text_color,
                );
                if active {
                    selected_rect = Some(egui::Rect::from_min_max(
                        egui::pos2(rect.left(), rect.bottom() - thickness),
                        egui::pos2(rect.right(), rect.bottom()),
                    ));
                }
                last = Some(response);
            }
        });
        if let Some(target) = selected_rect {
            let indicator = spring_rect(
                ui.ctx(),
                bar_id.with("ind"),
                target,
                tokens.motion.spring_layout,
            );
            slots.paint_tab_indicator(ui.painter(), indicator, color, thickness);
        }
        last.expect("tabs need at least one option")
    }
}

impl<T: PartialEq + Clone> Widget for Tabs<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}

pub struct Segmented<'a, T> {
    selected: &'a mut T,
    options: Vec<Choice<T>>,
}

impl<'a, T: PartialEq + Clone> Segmented<'a, T> {
    /// Bind the selected value. Options may be values (`T: Display`) or
    /// `(value, label)` pairs.
    pub fn new(
        selected: &'a mut T,
        options: impl IntoIterator<Item = impl Into<Choice<T>>>,
    ) -> Self {
        Self {
            selected,
            options: collect_choices(options),
        }
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let height = tokens.size.control_md;
        let pad = tokens.space.xs;
        let inner_h = (height - pad * 2.0).max(1.0);
        let mut widths = Vec::new();
        for option in &self.options {
            let w = ui.fonts(|f| {
                f.layout_no_wrap(
                    option.label.clone(),
                    FontId::proportional(tokens.font.sm),
                    tokens.color.fg,
                )
                .size()
                .x
            }) + tokens.space.lg;
            widths.push(w);
        }

        let mut selected_item = None;
        let mut items = Vec::new();
        let mut last = None;
        let selected_index = index_of(&self.options, self.selected);
        let frame = egui::Frame::NONE
            .fill(tokens.color.bg_sunken)
            .corner_radius(crate::contract::slots::radius(tokens.radius.md))
            .inner_margin(egui::Margin::same(pad.round() as i8))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.horizontal(|ui| {
                    for (i, option) in self.options.iter().enumerate() {
                        let (item, mut item_resp) =
                            ui.allocate_exact_size(vec2(widths[i], inner_h), Sense::click());
                        item_resp = item_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if item_resp.clicked() {
                            *self.selected = option.value.clone();
                            item_resp.mark_changed();
                        }
                        if selected_index == Some(i) || *self.selected == option.value {
                            selected_item = Some(item);
                        }
                        items.push((item, option.label.clone(), item_resp.hovered()));
                        last = Some(item_resp);
                    }
                });
            });

        let pill_id = frame.response.id.with("pill");
        if let Some(target) = selected_item {
            let pill = spring_rect(ui.ctx(), pill_id, target, tokens.motion.spring_layout);
            ui.painter()
                .rect_filled(pill, tokens.radius.sm, tokens.color.bg_elevated);
        }
        let selected_index = index_of(&self.options, self.selected);
        for (i, (item, label, hovered)) in items.iter().enumerate() {
            let active = selected_index == Some(i);
            ui.painter().text(
                item.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(tokens.font.sm),
                if active || *hovered {
                    tokens.color.fg
                } else {
                    tokens.color.fg_secondary
                },
            );
        }
        last.unwrap_or(frame.response)
    }
}

impl<T: PartialEq + Clone> Widget for Segmented<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}
