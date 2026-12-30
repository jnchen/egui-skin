//! Runtime theme store. Switching language or mode never touches widget code.

use std::sync::Arc;

use egui::{Context, Id, Stroke, Style, Visuals};

use crate::contract::override_slots::{compose_slots, SlotOverride};
use crate::contract::slots::{slots_for, StyleSlots};
use crate::themes::tokens_for;

use super::tokens::Tokens;

/// The four QSkin design languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeId {
    TDesign,
    AntDesign,
    ArcoDesign,
    Shadcn,
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [
        ThemeId::TDesign,
        ThemeId::AntDesign,
        ThemeId::ArcoDesign,
        ThemeId::Shadcn,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeId::TDesign => "TDesign",
            ThemeId::AntDesign => "Ant Design",
            ThemeId::ArcoDesign => "Arco Design",
            ThemeId::Shadcn => "shadcn",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ThemeId::TDesign => "tdesign",
            ThemeId::AntDesign => "ant",
            ThemeId::ArcoDesign => "arco",
            ThemeId::Shadcn => "shadcn",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "tdesign" | "td" => Some(ThemeId::TDesign),
            "ant" | "antd" | "ant-design" | "antdesign" => Some(ThemeId::AntDesign),
            "arco" | "arco-design" | "arcodesign" => Some(ThemeId::ArcoDesign),
            "shadcn" | "shad" => Some(ThemeId::Shadcn),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "light" => Some(Mode::Light),
            "dark" => Some(Mode::Dark),
            _ => None,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Mode::Light => Mode::Dark,
            Mode::Dark => Mode::Light,
        }
    }
}

#[derive(Clone)]
struct ThemeState {
    id: ThemeId,
    mode: Mode,
    tokens: Tokens,
    base_slots: Arc<dyn StyleSlots>,
    slot_override: SlotOverride,
    slots: Arc<dyn StyleSlots>,
}

impl ThemeState {
    fn from_theme(id: ThemeId, mode: Mode) -> Self {
        let tokens = tokens_for(id, mode);
        let base_slots = slots_for(id);
        Self {
            id,
            mode,
            tokens,
            slots: base_slots.clone(),
            base_slots,
            slot_override: SlotOverride::new(),
        }
    }

    fn recompose_slots(&mut self) {
        self.slots = compose_slots(self.base_slots.clone(), self.slot_override.clone());
    }
}

fn state_id() -> Id {
    Id::new("egui_skin_theme_state")
}

fn ensure(ctx: &Context) -> ThemeState {
    if let Some(state) = ctx.data(|d| d.get_temp::<ThemeState>(state_id())) {
        return state;
    }
    apply_theme(ctx, ThemeId::TDesign, Mode::Light);
    ctx.data(|d| {
        d.get_temp::<ThemeState>(state_id())
            .expect("theme installed")
    })
}

/// Install a design language and mode. Widget code stays unchanged.
///
/// Calling this every frame with the same language and mode is a no-op, so
/// hosts can keep the call in `update`. That no-op also leaves an installed
/// slot or token override in place. A real language or mode change restores
/// that theme's tokens and slots, and starts a color cross-fade.
/// [`crate::foundation::motion::painted_tokens`] is what widgets paint with,
/// while [`current_tokens`] stays the exact target.
pub fn apply_theme(ctx: &Context, id: ThemeId, mode: Mode) {
    crate::foundation::focus::track_focus_modality(ctx);
    let tokens = tokens_for(id, mode);
    if let Some(prev) = ctx.data(|d| d.get_temp::<ThemeState>(state_id())) {
        if prev.id == id && prev.mode == mode {
            return;
        }
        crate::foundation::motion::begin_theme_transition(ctx, prev.tokens, tokens);
    }
    let state = ThemeState::from_theme(id, mode);
    store_state(ctx, state);
    apply_egui_visuals(ctx, &tokens, mode);
    if crate::foundation::motion::reduced_motion(ctx) {
        ctx.style_mut(|s| s.animation_time = 0.0);
    }
}

fn store_state(ctx: &Context, state: ThemeState) {
    ctx.data_mut(|d| d.insert_temp(state_id(), state));
}

/// Replace the active tokens. Built-in widgets and custom drawing read these
/// values until [`apply_theme`] changes language or mode.
pub fn install_tokens(ctx: &Context, tokens: Tokens) {
    let mut state = ensure(ctx);
    if state.tokens == tokens {
        return;
    }
    crate::foundation::motion::begin_theme_transition(ctx, state.tokens, tokens);
    state.tokens = tokens;
    let mode = state.mode;
    store_state(ctx, state);
    apply_egui_visuals(ctx, &tokens, mode);
    if crate::foundation::motion::reduced_motion(ctx) {
        ctx.style_mut(|s| s.animation_time = 0.0);
    }
}

/// Edit the active tokens in place.
pub fn update_tokens(ctx: &Context, edit: impl FnOnce(&mut Tokens)) {
    let mut tokens = current_tokens(ctx);
    edit(&mut tokens);
    install_tokens(ctx, tokens);
}

/// Replace every style slot. Built-in widgets paint with `slots`.
pub fn install_slots(ctx: &Context, slots: impl StyleSlots + 'static) {
    install_slots_arc(ctx, Arc::new(slots));
}

/// Replace every style slot with an existing trait object.
///
/// This replaces the base slots and clears any partial override. Calling it
/// every frame replaces the base again; it does not wrap the previous install.
pub fn install_slots_arc(ctx: &Context, slots: Arc<dyn StyleSlots>) {
    let mut state = ensure(ctx);
    if Arc::ptr_eq(&state.base_slots, &slots) && state.slot_override.is_empty() {
        return;
    }
    state.base_slots = slots;
    state.slot_override = SlotOverride::new();
    state.recompose_slots();
    store_state(ctx, state);
}

/// Replace only the supplied slot decisions. Unspecified decisions keep the
/// current implementation, including an earlier override of a different
/// decision. Installing the same decisions again replaces those closures and
/// does not nest another wrapper.
pub fn install_slot_override(ctx: &Context, patch: SlotOverride) {
    if patch.is_empty() {
        return;
    }
    let mut state = ensure(ctx);
    state.slot_override.merge(patch);
    state.recompose_slots();
    store_state(ctx, state);
}

/// Restore the current language and mode's built-in tokens and slots.
pub fn clear_style_overrides(ctx: &Context) {
    let state = ensure(ctx);
    apply_theme_force(ctx, state.id, state.mode);
}

fn apply_theme_force(ctx: &Context, id: ThemeId, mode: Mode) {
    let tokens = tokens_for(id, mode);
    if let Some(prev) = ctx.data(|d| d.get_temp::<ThemeState>(state_id())) {
        if prev.tokens != tokens {
            crate::foundation::motion::begin_theme_transition(ctx, prev.tokens, tokens);
        }
    }
    store_state(ctx, ThemeState::from_theme(id, mode));
    apply_egui_visuals(ctx, &tokens, mode);
    if crate::foundation::motion::reduced_motion(ctx) {
        ctx.style_mut(|s| s.animation_time = 0.0);
    }
}

pub fn set_mode(ctx: &Context, mode: Mode) {
    let id = current_theme_id(ctx);
    apply_theme(ctx, id, mode);
}

pub fn toggle_mode(ctx: &Context) {
    set_mode(ctx, current_mode(ctx).toggle());
}

pub fn current_tokens(ctx: &Context) -> Tokens {
    crate::foundation::focus::track_focus_modality(ctx);
    ensure(ctx).tokens
}

pub fn current_theme_id(ctx: &Context) -> ThemeId {
    ensure(ctx).id
}

pub fn current_mode(ctx: &Context) -> Mode {
    ensure(ctx).mode
}

pub fn current_slots(ctx: &Context) -> Arc<dyn StyleSlots> {
    ensure(ctx).slots
}

fn apply_egui_visuals(ctx: &Context, tokens: &Tokens, mode: Mode) {
    let mut visuals = match mode {
        Mode::Light => Visuals::light(),
        Mode::Dark => Visuals::dark(),
    };
    visuals.override_text_color = Some(tokens.color.fg);
    visuals.panel_fill = tokens.color.bg;
    visuals.window_fill = tokens.color.bg_elevated;
    visuals.extreme_bg_color = tokens.color.bg_sunken;
    visuals.faint_bg_color = tokens.color.bg_subtle;
    visuals.widgets.noninteractive.bg_fill = tokens.color.bg;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, tokens.color.fg);
    visuals.widgets.inactive.bg_fill = tokens.color.bg_elevated;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, tokens.color.fg);
    visuals.widgets.hovered.bg_fill = tokens.color.bg_subtle;
    visuals.widgets.active.bg_fill = tokens.color.brand_subtle;
    visuals.selection.bg_fill = tokens.color.brand_subtle;
    visuals.selection.stroke = Stroke::new(1.0_f32, tokens.color.brand);
    visuals.hyperlink_color = tokens.color.brand;
    visuals.window_stroke = Stroke::new(1.0_f32, tokens.color.border);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, tokens.color.border);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, tokens.color.border);
    visuals.code_bg_color = tokens.color.bg_sunken;
    visuals.error_fg_color = tokens.color.danger;
    visuals.warn_fg_color = tokens.color.warning;
    // Keep leftover egui chrome from introducing heavy shadows.
    visuals.popup_shadow = Default::default();
    visuals.window_shadow = Default::default();
    visuals.clip_rect_margin = 3.0;

    ctx.set_visuals(visuals);
    ctx.style_mut(|style: &mut Style| {
        style.animation_time = tokens.motion.fast_secs();
        style.spacing.item_spacing = egui::vec2(tokens.space.sm, tokens.space.sm);
        style.spacing.button_padding = egui::vec2(tokens.space.md, tokens.space.xs);
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, tokens.color.brand);
    });
}
