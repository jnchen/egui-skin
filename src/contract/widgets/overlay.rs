use egui::{vec2, Align2, FontId, Id, Response, Sense, Ui};

use crate::foundation::motion::{animate_presence, fade_color, painted_tokens};

use super::slots;

/// Hover overlay anchored to an existing widget [`Response`].
///
/// Tooltips are not `ui.add` widgets: they need the anchor response from
/// the control they describe. Call [`Tooltip::show`] after drawing that
/// control.
pub struct Tooltip;

impl Tooltip {
    /// Paint the tooltip when `response` is hovered.
    pub fn show(response: &Response, text: impl Into<String>) {
        let text = text.into();
        let ctx = &response.ctx;
        let tokens = painted_tokens(ctx);
        let slots = slots_from_ctx(ctx);
        let presence = animate_presence(
            ctx,
            Id::new("egui_skin_tooltip_p").with(response.id),
            response.hovered(),
            tokens.motion.fast_secs(),
        );
        if presence <= 0.01 {
            return;
        }
        let anchor = super::anchor_rect(response);
        let pos = egui::pos2(
            anchor.left(),
            anchor.bottom() + 6.0 + (1.0 - presence) * 6.0,
        );
        egui::Area::new(Id::new("egui_skin_tooltip").with(response.id))
            .order(egui::Order::Tooltip)
            .fixed_pos(pos)
            .interactable(false)
            .show(ctx, |ui| {
                let galley = ui.fonts(|f| {
                    f.layout_no_wrap(
                        text.clone(),
                        FontId::proportional(tokens.font.xs),
                        fade_color(tokens.color.fg, presence),
                    )
                });
                let pad = vec2(8.0, 6.0);
                let size = galley.size() + pad * 2.0;
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                slots.paint_overlay(
                    ui.painter(),
                    rect,
                    &tokens,
                    fade_color(slots.overlay_fill(&tokens), presence),
                    fade_color(tokens.color.border, presence),
                    tokens.radius.sm,
                );
                ui.painter().galley(
                    rect.min + pad,
                    galley,
                    fade_color(tokens.color.fg, presence),
                );
            });
    }
}

fn slots_from_ctx(ctx: &egui::Context) -> std::sync::Arc<dyn crate::contract::slots::StyleSlots> {
    crate::foundation::theme::current_slots(ctx)
}

/// Click overlay anchored to an existing widget [`Response`].
///
/// Popovers are not `ui.add` widgets: they need the anchor response and a
/// caller-owned open flag. Call [`Popover::show`] after drawing the anchor.
pub struct Popover<'a> {
    open: &'a mut bool,
    title: String,
    body: String,
}

impl<'a> Popover<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            body: body.into(),
        }
    }

    /// Paint the popover next to `anchor` while `open` is true.
    pub fn show(self, ui: &mut Ui, anchor: &Response) {
        let tokens = painted_tokens(ui.ctx());
        let slots = slots(ui);
        let presence = animate_presence(
            ui.ctx(),
            Id::new("egui_skin_popover_p").with(anchor.id),
            *self.open,
            tokens.motion.normal_secs(),
        );
        if presence <= 0.01 {
            return;
        }
        let popup_h = 88.0;
        let anchor_rect = super::anchor_rect(anchor);
        let below = anchor_rect.bottom() + 6.0;
        let screen_bottom = ui.ctx().screen_rect().bottom();
        let origin = if below + popup_h > screen_bottom - 8.0 {
            egui::pos2(anchor_rect.left(), anchor_rect.top() - popup_h - 6.0)
        } else {
            egui::pos2(anchor_rect.left(), below)
        };
        let pos = origin + egui::vec2(0.0, (1.0 - presence) * 8.0);
        egui::Area::new(Id::new("egui_skin_popover").with(anchor.id))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                let width = 240.0;
                let height = 88.0;
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                slots.paint_overlay(
                    ui.painter(),
                    rect,
                    &tokens,
                    fade_color(slots.overlay_fill(&tokens), presence),
                    fade_color(tokens.color.border, presence),
                    tokens.radius.lg,
                );
                ui.painter().text(
                    egui::pos2(rect.left() + 12.0, rect.top() + 18.0),
                    Align2::LEFT_CENTER,
                    &self.title,
                    FontId::proportional(tokens.font.sm),
                    fade_color(tokens.color.fg, presence),
                );
                ui.painter().text(
                    egui::pos2(rect.left() + 12.0, rect.top() + 44.0),
                    Align2::LEFT_CENTER,
                    &self.body,
                    FontId::proportional(tokens.font.xs),
                    fade_color(tokens.color.fg_secondary, presence),
                );
            });
        if !*self.open {
            return;
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            *self.open = false;
        }
        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(ptr) = ui.input(|i| i.pointer.interact_pos()) {
                let popup = egui::Rect::from_min_size(origin, vec2(240.0, popup_h));
                if !anchor_rect.contains(ptr) && !popup.contains(ptr) {
                    *self.open = false;
                }
            }
        }
    }
}
