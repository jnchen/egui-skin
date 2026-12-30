//! Replaceable style slots. Controls own state and interaction; slots only
//! map that state onto tokens and paint. Switching themes never changes
//! widget or app code.

use std::sync::Arc;

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::foundation::color::composite_over;
use crate::foundation::state::{resolve_field_state, FieldState};
use crate::foundation::theme::ThemeId;
use crate::foundation::tokens::Tokens;

use super::{ButtonVariant, ControlSize};

/// Snapshot of a button the slot is allowed to read.
#[derive(Clone, Copy, Debug)]
pub struct ButtonVisual {
    pub variant: ButtonVariant,
    pub hovered: bool,
    pub pressed: bool,
    pub enabled: bool,
    pub focused: bool,
    pub loading: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FieldVisual {
    pub hovered: bool,
    pub focused: bool,
    pub enabled: bool,
    pub error: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ToggleVisual {
    pub checked: bool,
    pub indeterminate: bool,
    pub hovered: bool,
    pub enabled: bool,
    pub focused: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ButtonPaint {
    pub fill: Color32,
    pub border: Color32,
    pub border_width: f32,
    pub text: Color32,
    pub opacity: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FieldPaint {
    pub fill: Color32,
    pub border: Color32,
    pub border_width: f32,
    pub halo: Option<(Color32, f32, f32)>,
    pub state: FieldState,
}

/// Resolved button chrome passed to [`StyleSlots::paint_button`].
pub struct ButtonChrome<'a> {
    pub rect: Rect,
    pub paint_rect: Rect,
    pub tokens: &'a Tokens,
    pub visual: ButtonVisual,
    pub paint: ButtonPaint,
    pub fill: Color32,
    pub border: Color32,
    pub text: &'a str,
    pub font_size: f32,
    pub load_t: f32,
    pub done_t: f32,
    pub pad_x: f32,
}

/// Resolved field chrome passed to [`StyleSlots::paint_field`].
pub struct FieldChrome<'a> {
    pub rect: Rect,
    pub tokens: &'a Tokens,
    pub paint: FieldPaint,
    pub fill: Color32,
    pub border: Color32,
    pub radius: f32,
}

/// Resolved checkbox chrome passed to [`StyleSlots::paint_checkbox`].
pub struct CheckboxChrome<'a> {
    pub rect: Rect,
    pub box_rect: Rect,
    pub tokens: &'a Tokens,
    pub visual: ToggleVisual,
    pub fill: Color32,
    pub border: Color32,
    pub border_width: f32,
    pub text: &'a str,
}

/// Resolved radio chrome passed to [`StyleSlots::paint_radio`].
pub struct RadioChrome<'a> {
    pub rect: Rect,
    pub circle: Rect,
    pub tokens: &'a Tokens,
    pub visual: ToggleVisual,
    pub style: RadioStyle,
    pub text: &'a str,
    pub enabled: bool,
}

/// Resolved switch chrome passed to [`StyleSlots::paint_switch`].
pub struct SwitchChrome<'a> {
    pub rect: Rect,
    pub track_rect: Rect,
    pub tokens: &'a Tokens,
    pub visual: ToggleVisual,
    pub track: Color32,
    pub knob_t: f32,
    pub text: &'a str,
    pub enabled: bool,
    pub hovered: bool,
}

/// Theme-replaceable painters. Implementations must not mutate control state
/// and must not introduce interaction.
pub trait StyleSlots: Send + Sync {
    fn button_paint(&self, tokens: &Tokens, visual: ButtonVisual) -> ButtonPaint;
    fn field_paint(&self, tokens: &Tokens, visual: FieldVisual) -> FieldPaint;
    fn checkbox_fill(&self, tokens: &Tokens, visual: ToggleVisual) -> (Color32, Color32, f32);
    fn radio_style(&self, tokens: &Tokens, visual: ToggleVisual) -> RadioStyle;
    fn switch_track(&self, tokens: &Tokens, visual: ToggleVisual) -> Color32;
    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32);
    fn overlay_fill(&self, tokens: &Tokens) -> Color32;
    fn button_uses_medium_weight(&self) -> bool;
    fn radio_dot_size(&self) -> f32;

    fn paint_button(&self, ui: &egui::Ui, chrome: &ButtonChrome<'_>) {
        paint_button_chrome(ui, chrome, self.button_uses_medium_weight());
    }

    fn paint_field(&self, painter: &Painter, chrome: &FieldChrome<'_>) {
        paint_field(
            painter,
            chrome.rect,
            chrome.radius,
            &FieldPaint {
                fill: chrome.fill,
                border: chrome.border,
                border_width: chrome.paint.border_width,
                halo: chrome.paint.halo,
                state: chrome.paint.state,
            },
        );
    }

    fn paint_checkbox(&self, ui: &egui::Ui, chrome: &CheckboxChrome<'_>) {
        paint_checkbox_chrome(ui, chrome);
    }

    fn paint_radio(&self, ui: &egui::Ui, chrome: &RadioChrome<'_>) {
        paint_radio_chrome(ui, chrome, self.radio_dot_size());
    }

    fn paint_switch(&self, ui: &egui::Ui, chrome: &SwitchChrome<'_>) {
        paint_switch_chrome(ui, chrome);
    }

    fn paint_tab_indicator(&self, painter: &Painter, rect: Rect, color: Color32, thickness: f32) {
        painter.rect_filled(rect, thickness / 2.0, color);
    }

    fn paint_overlay(
        &self,
        painter: &Painter,
        rect: Rect,
        tokens: &Tokens,
        fill: Color32,
        border: Color32,
        radius: f32,
    ) {
        paint_rounded(painter, rect, radius, fill, border, 1.0);
        let _ = tokens;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RadioStyle {
    pub fill: Color32,
    pub border: Color32,
    pub border_width: f32,
    pub dot: Color32,
    pub outline_strategy: bool,
}

pub fn slots_for(id: ThemeId) -> Arc<dyn StyleSlots> {
    match id {
        ThemeId::TDesign => Arc::new(TDesignSlots),
        ThemeId::AntDesign => Arc::new(AntSlots),
        ThemeId::ArcoDesign => Arc::new(ArcoSlots),
        ThemeId::Shadcn => Arc::new(ShadcnSlots),
    }
}

fn emphasis(variant: ButtonVariant) -> bool {
    matches!(variant, ButtonVariant::Primary | ButtonVariant::Danger)
}

fn borderless(variant: ButtonVariant) -> bool {
    matches!(variant, ButtonVariant::Ghost | ButtonVariant::Text)
}

// ── TDesign ────────────────────────────────────────────────────────────

struct TDesignSlots;

impl StyleSlots for TDesignSlots {
    fn button_paint(&self, tokens: &Tokens, v: ButtonVisual) -> ButtonPaint {
        let enabled = v.enabled;
        let text = tdesign_button_text(tokens, v, enabled);
        if !enabled {
            let fill = if emphasis(v.variant) {
                tokens.color.brand_subtle
            } else if borderless(v.variant) {
                Color32::TRANSPARENT
            } else {
                tokens.color.bg_subtle
            };
            return ButtonPaint {
                fill,
                border: tokens.color.border,
                border_width: if v.variant == ButtonVariant::Text || emphasis(v.variant) {
                    0.0
                } else {
                    1.0
                },
                text,
                opacity: 1.0,
            };
        }
        let fill = match v.variant {
            ButtonVariant::Primary => {
                if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.brand
                }
            }
            ButtonVariant::Danger => {
                if v.pressed {
                    tokens.color.danger_active
                } else if v.hovered {
                    tokens.color.danger_hover
                } else {
                    tokens.color.danger
                }
            }
            ButtonVariant::Ghost | ButtonVariant::Text => {
                if v.hovered || v.pressed {
                    tokens.color.brand_subtle
                } else {
                    Color32::TRANSPARENT
                }
            }
            ButtonVariant::Default => {
                if v.pressed {
                    tokens.color.bg_subtle
                } else {
                    tokens.color.bg_elevated
                }
            }
        };
        let (border, border_width) = match v.variant {
            ButtonVariant::Primary | ButtonVariant::Danger | ButtonVariant::Text => {
                (Color32::TRANSPARENT, 0.0)
            }
            ButtonVariant::Ghost | ButtonVariant::Default => {
                let c = if v.hovered || v.pressed {
                    tokens.color.brand
                } else {
                    tokens.color.border_strong
                };
                (c, 1.0)
            }
        };
        ButtonPaint {
            fill,
            border,
            border_width,
            text,
            opacity: 1.0,
        }
    }

    fn field_paint(&self, tokens: &Tokens, v: FieldVisual) -> FieldPaint {
        tdesign_like_field(tokens, v, false)
    }

    fn checkbox_fill(&self, tokens: &Tokens, v: ToggleVisual) -> (Color32, Color32, f32) {
        checkbox_filled(tokens, v)
    }

    fn radio_style(&self, tokens: &Tokens, v: ToggleVisual) -> RadioStyle {
        radio_filled(tokens, v)
    }

    fn switch_track(&self, tokens: &Tokens, v: ToggleVisual) -> Color32 {
        switch_track_basic(tokens, v)
    }

    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32) {
        (tokens.color.brand, 3.0)
    }

    fn overlay_fill(&self, tokens: &Tokens) -> Color32 {
        tokens.color.bg_elevated
    }

    fn button_uses_medium_weight(&self) -> bool {
        false
    }

    fn radio_dot_size(&self) -> f32 {
        8.0
    }
}

fn tdesign_button_text(tokens: &Tokens, v: ButtonVisual, enabled: bool) -> Color32 {
    if !enabled {
        return tokens.color.fg_disabled;
    }
    match v.variant {
        ButtonVariant::Primary | ButtonVariant::Danger => tokens.color.on_brand,
        ButtonVariant::Ghost | ButtonVariant::Text => {
            if v.hovered {
                tokens.color.brand_hover
            } else {
                tokens.color.brand
            }
        }
        ButtonVariant::Default => {
            if v.hovered || v.pressed {
                tokens.color.brand
            } else {
                composite_over(tokens.color.fg, tokens.color.bg_elevated)
            }
        }
    }
}

fn tdesign_like_field(tokens: &Tokens, v: FieldVisual, ant_hover: bool) -> FieldPaint {
    let state = resolve_field_state(v.error, v.enabled, v.focused, v.hovered);
    let fill = if !v.enabled && !v.error {
        tokens.color.bg_subtle
    } else {
        tokens.color.bg_elevated
    };
    let border = match state {
        FieldState::Error => tokens.color.danger,
        FieldState::Disabled => tokens.color.border_strong,
        FieldState::Focus => tokens.color.brand,
        FieldState::Hover => {
            if ant_hover {
                tokens.color.brand_hover
            } else {
                tokens.color.brand
            }
        }
        FieldState::Normal => tokens.color.border_strong,
    };
    let halo = if v.enabled && (v.focused || v.error) {
        let color = if v.error {
            tokens.color.danger_subtle
        } else {
            tokens.color.focus_halo
        };
        Some((color, 2.0, 0.0))
    } else {
        None
    };
    FieldPaint {
        fill,
        border,
        border_width: 1.0,
        halo,
        state,
    }
}

// ── Ant Design ─────────────────────────────────────────────────────────

struct AntSlots;

impl StyleSlots for AntSlots {
    fn button_paint(&self, tokens: &Tokens, v: ButtonVisual) -> ButtonPaint {
        let enabled = v.enabled;
        let text = ant_button_text(tokens, v, enabled);
        if !enabled {
            return ButtonPaint {
                fill: if borderless(v.variant) {
                    Color32::TRANSPARENT
                } else {
                    tokens.color.bg_subtle
                },
                border: tokens.color.border_strong,
                border_width: if v.variant == ButtonVariant::Text || emphasis(v.variant) {
                    0.0
                } else {
                    1.0
                },
                text,
                opacity: 1.0,
            };
        }
        let fill = match v.variant {
            ButtonVariant::Primary => {
                if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.brand
                }
            }
            ButtonVariant::Danger => {
                if v.pressed {
                    tokens.color.danger_active
                } else if v.hovered {
                    tokens.color.danger_hover
                } else {
                    tokens.color.danger
                }
            }
            ButtonVariant::Text => {
                if v.hovered || v.pressed {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 10)
                } else {
                    Color32::TRANSPARENT
                }
            }
            ButtonVariant::Ghost | ButtonVariant::Default => tokens.color.bg_elevated,
        };
        let (border, border_width) = match v.variant {
            ButtonVariant::Primary | ButtonVariant::Danger | ButtonVariant::Text => {
                (Color32::TRANSPARENT, 0.0)
            }
            ButtonVariant::Ghost => {
                let c = if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.border_strong
                };
                (c, 1.0)
            }
            ButtonVariant::Default => {
                let c = if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.border_strong
                };
                (c, 1.0)
            }
        };
        ButtonPaint {
            fill,
            border,
            border_width,
            text,
            opacity: 1.0,
        }
    }

    fn field_paint(&self, tokens: &Tokens, v: FieldVisual) -> FieldPaint {
        tdesign_like_field(tokens, v, true)
    }

    fn checkbox_fill(&self, tokens: &Tokens, v: ToggleVisual) -> (Color32, Color32, f32) {
        checkbox_filled(tokens, v)
    }

    fn radio_style(&self, tokens: &Tokens, v: ToggleVisual) -> RadioStyle {
        radio_filled(tokens, v)
    }

    fn switch_track(&self, tokens: &Tokens, v: ToggleVisual) -> Color32 {
        switch_track_basic(tokens, v)
    }

    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32) {
        (tokens.color.brand, 2.0)
    }

    fn overlay_fill(&self, tokens: &Tokens) -> Color32 {
        tokens.color.bg_elevated
    }

    fn button_uses_medium_weight(&self) -> bool {
        false
    }

    fn radio_dot_size(&self) -> f32 {
        8.0
    }
}

fn ant_button_text(tokens: &Tokens, v: ButtonVisual, enabled: bool) -> Color32 {
    if !enabled {
        return tokens.color.fg_disabled;
    }
    match v.variant {
        ButtonVariant::Primary | ButtonVariant::Danger => tokens.color.on_brand,
        ButtonVariant::Text => composite_over(tokens.color.fg, tokens.color.bg),
        ButtonVariant::Ghost | ButtonVariant::Default => {
            if v.pressed {
                tokens.color.brand_active
            } else if v.hovered {
                tokens.color.brand_hover
            } else {
                composite_over(tokens.color.fg, tokens.color.bg_elevated)
            }
        }
    }
}

// ── Arco Design ────────────────────────────────────────────────────────

struct ArcoSlots;

impl StyleSlots for ArcoSlots {
    fn button_paint(&self, tokens: &Tokens, v: ButtonVisual) -> ButtonPaint {
        let enabled = v.enabled;
        let text = arco_button_text(tokens, v, enabled);
        if !enabled {
            return ButtonPaint {
                fill: if emphasis(v.variant) {
                    tokens.color.brand_subtle
                } else {
                    tokens.color.bg_subtle
                },
                border: tokens.color.border,
                border_width: if v.variant == ButtonVariant::Ghost {
                    1.0
                } else {
                    0.0
                },
                text,
                opacity: 1.0,
            };
        }
        let fill = match v.variant {
            ButtonVariant::Primary => {
                if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.brand
                }
            }
            ButtonVariant::Danger => {
                if v.pressed {
                    tokens.color.danger_active
                } else if v.hovered {
                    tokens.color.danger_hover
                } else {
                    tokens.color.danger
                }
            }
            ButtonVariant::Ghost => {
                if v.hovered || v.pressed {
                    tokens.color.bg_subtle
                } else {
                    tokens.color.bg_elevated
                }
            }
            ButtonVariant::Text => {
                if v.pressed {
                    tokens.color.fill_active
                } else if v.hovered {
                    tokens.color.bg_sunken
                } else {
                    Color32::TRANSPARENT
                }
            }
            ButtonVariant::Default => {
                if v.pressed {
                    tokens.color.fill_active
                } else if v.hovered {
                    tokens.color.fill_hover
                } else {
                    tokens.color.bg_sunken
                }
            }
        };
        let (border, border_width) = if v.variant == ButtonVariant::Ghost {
            let c = if v.pressed {
                tokens.color.brand_active
            } else if v.hovered {
                tokens.color.brand
            } else {
                tokens.color.border_strong
            };
            (c, 1.0)
        } else {
            (Color32::TRANSPARENT, 0.0)
        };
        ButtonPaint {
            fill,
            border,
            border_width,
            text,
            opacity: 1.0,
        }
    }

    fn field_paint(&self, tokens: &Tokens, v: FieldVisual) -> FieldPaint {
        // Arco signature: gray idle fill, brightens to white on focus.
        let state = resolve_field_state(v.error, v.enabled, v.focused, v.hovered);
        let fill = if !v.enabled && !v.error {
            tokens.color.bg_subtle
        } else if v.focused || v.error {
            tokens.color.bg_elevated
        } else if v.hovered {
            tokens.color.fill_hover
        } else {
            tokens.color.bg_sunken
        };
        let (border, border_width) = match state {
            FieldState::Error => (tokens.color.danger, 1.0),
            FieldState::Focus => (tokens.color.brand, 1.0),
            _ => (Color32::TRANSPARENT, 0.0),
        };
        let halo = if v.enabled && v.focused && !v.error {
            Some((tokens.color.focus_halo, 3.0, 0.0))
        } else if v.error {
            Some((tokens.color.danger_subtle, 3.0, 0.0))
        } else {
            None
        };
        FieldPaint {
            fill,
            border,
            border_width,
            halo,
            state,
        }
    }

    fn checkbox_fill(&self, tokens: &Tokens, v: ToggleVisual) -> (Color32, Color32, f32) {
        checkbox_filled(tokens, v)
    }

    fn radio_style(&self, tokens: &Tokens, v: ToggleVisual) -> RadioStyle {
        radio_filled(tokens, v)
    }

    fn switch_track(&self, tokens: &Tokens, v: ToggleVisual) -> Color32 {
        switch_track_basic(tokens, v)
    }

    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32) {
        (tokens.color.brand, 2.0)
    }

    fn overlay_fill(&self, tokens: &Tokens) -> Color32 {
        tokens.color.bg_elevated
    }

    fn button_uses_medium_weight(&self) -> bool {
        false
    }

    fn radio_dot_size(&self) -> f32 {
        6.0
    }
}

fn arco_button_text(tokens: &Tokens, v: ButtonVisual, enabled: bool) -> Color32 {
    if !enabled {
        return tokens.color.fg_disabled;
    }
    match v.variant {
        ButtonVariant::Primary | ButtonVariant::Danger => tokens.color.on_brand,
        ButtonVariant::Ghost => {
            if v.pressed {
                tokens.color.brand_active
            } else if v.hovered {
                tokens.color.brand
            } else {
                tokens.color.fg
            }
        }
        ButtonVariant::Text => {
            if v.hovered || v.pressed {
                tokens.color.fg
            } else {
                tokens.color.fg_secondary
            }
        }
        ButtonVariant::Default => tokens.color.fg,
    }
}

// ── shadcn ─────────────────────────────────────────────────────────────

struct ShadcnSlots;

impl StyleSlots for ShadcnSlots {
    fn button_paint(&self, tokens: &Tokens, v: ButtonVisual) -> ButtonPaint {
        let enabled = v.enabled;
        let text = shadcn_button_text(tokens, v, enabled);
        if !enabled {
            return ButtonPaint {
                fill: if emphasis(v.variant) || v.variant == ButtonVariant::Default {
                    tokens.color.bg_sunken
                } else {
                    Color32::TRANSPARENT
                },
                border: Color32::TRANSPARENT,
                border_width: 0.0,
                text,
                opacity: 0.5,
            };
        }
        let fill = match v.variant {
            ButtonVariant::Primary | ButtonVariant::Default => {
                if v.pressed {
                    tokens.color.brand_active
                } else if v.hovered {
                    tokens.color.brand_hover
                } else {
                    tokens.color.brand
                }
            }
            ButtonVariant::Danger => {
                if v.pressed {
                    tokens.color.danger_active
                } else if v.hovered {
                    tokens.color.danger_hover
                } else {
                    tokens.color.danger
                }
            }
            ButtonVariant::Ghost => {
                if v.hovered || v.pressed {
                    tokens.color.brand_subtle
                } else {
                    Color32::TRANSPARENT
                }
            }
            ButtonVariant::Text => Color32::TRANSPARENT,
        };
        ButtonPaint {
            fill,
            border: Color32::TRANSPARENT,
            border_width: 0.0,
            text,
            opacity: 1.0,
        }
    }

    fn field_paint(&self, tokens: &Tokens, v: FieldVisual) -> FieldPaint {
        let state = resolve_field_state(v.error, v.enabled, v.focused, v.hovered);
        let fill = if !v.enabled {
            tokens.color.bg_sunken
        } else {
            Color32::TRANSPARENT
        };
        let border = if v.error {
            tokens.color.danger
        } else if v.hovered && v.enabled && !v.focused {
            tokens.color.border_strong
        } else {
            tokens.color.border
        };
        let halo = if v.enabled && (v.focused || v.error) {
            let color = if v.error {
                tokens.color.danger
            } else {
                tokens.color.focus_halo
            };
            Some((color, tokens.size.focus_ring, tokens.size.focus_offset))
        } else {
            None
        };
        FieldPaint {
            fill,
            border,
            border_width: 1.0,
            halo,
            state,
        }
    }

    fn checkbox_fill(&self, tokens: &Tokens, v: ToggleVisual) -> (Color32, Color32, f32) {
        checkbox_filled(tokens, v)
    }

    fn radio_style(&self, tokens: &Tokens, v: ToggleVisual) -> RadioStyle {
        let on = v.checked;
        let border = if !v.enabled {
            tokens.color.border
        } else if on || v.hovered {
            tokens.color.brand
        } else {
            tokens.color.border_strong
        };
        RadioStyle {
            fill: tokens.color.bg,
            border,
            border_width: 1.0,
            dot: if v.enabled {
                tokens.color.brand
            } else {
                tokens.color.fg_disabled
            },
            outline_strategy: true,
        }
    }

    fn switch_track(&self, tokens: &Tokens, v: ToggleVisual) -> Color32 {
        switch_track_basic(tokens, v)
    }

    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32) {
        (tokens.color.fg, 2.0)
    }

    fn overlay_fill(&self, tokens: &Tokens) -> Color32 {
        tokens.color.bg_elevated
    }

    fn button_uses_medium_weight(&self) -> bool {
        true
    }

    fn radio_dot_size(&self) -> f32 {
        10.0
    }
}

fn shadcn_button_text(tokens: &Tokens, v: ButtonVisual, enabled: bool) -> Color32 {
    if !enabled {
        return tokens.color.fg_disabled;
    }
    match v.variant {
        ButtonVariant::Primary | ButtonVariant::Default | ButtonVariant::Danger => {
            tokens.color.on_brand
        }
        ButtonVariant::Ghost | ButtonVariant::Text => tokens.color.fg,
    }
}

// ── shared indicator helpers ───────────────────────────────────────────

fn checkbox_filled(tokens: &Tokens, v: ToggleVisual) -> (Color32, Color32, f32) {
    let on = v.checked || v.indeterminate;
    if !v.enabled {
        let fill = if on {
            tokens.color.bg_sunken
        } else {
            tokens.color.bg_subtle
        };
        return (fill, tokens.color.border, if on { 0.0 } else { 1.0 });
    }
    if on {
        (tokens.color.brand, Color32::TRANSPARENT, 0.0)
    } else if v.hovered {
        (tokens.color.bg_subtle, tokens.color.brand, 1.0)
    } else {
        (tokens.color.bg_elevated, tokens.color.border_strong, 1.0)
    }
}

fn radio_filled(tokens: &Tokens, v: ToggleVisual) -> RadioStyle {
    let on = v.checked;
    if !v.enabled {
        return RadioStyle {
            fill: if on {
                tokens.color.bg_sunken
            } else {
                tokens.color.bg_subtle
            },
            border: tokens.color.border,
            border_width: if on { 0.0 } else { 1.0 },
            dot: tokens.color.fg_disabled,
            outline_strategy: false,
        };
    }
    if on {
        RadioStyle {
            fill: tokens.color.brand,
            border: Color32::TRANSPARENT,
            border_width: 0.0,
            dot: tokens.color.on_brand,
            outline_strategy: false,
        }
    } else {
        RadioStyle {
            fill: if v.hovered {
                tokens.color.bg_subtle
            } else {
                tokens.color.bg_elevated
            },
            border: if v.hovered {
                tokens.color.brand
            } else {
                tokens.color.border_strong
            },
            border_width: 1.0,
            dot: tokens.color.on_brand,
            outline_strategy: false,
        }
    }
}

fn switch_track_basic(tokens: &Tokens, v: ToggleVisual) -> Color32 {
    if !v.enabled {
        if v.checked {
            tokens.color.brand_subtle
        } else {
            tokens.color.bg_sunken
        }
    } else if v.checked {
        tokens.color.brand
    } else {
        tokens.color.border_strong
    }
}

/// Convert an f32 design radius into egui's corner type.
pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.max(0.0).round().clamp(0.0, 255.0) as u8)
}

/// Paint a rounded rect with optional halo. Used by buttons, inputs, overlays.
pub fn paint_rounded(
    painter: &Painter,
    rect: Rect,
    radius_px: f32,
    fill: Color32,
    border: Color32,
    border_width: f32,
) {
    if fill.a() > 0 {
        painter.rect_filled(rect, radius(radius_px), fill);
    }
    if border_width > 0.0 && border.a() > 0 {
        painter.rect_stroke(
            rect,
            radius(radius_px),
            Stroke::new(border_width, border),
            StrokeKind::Inside,
        );
    }
}

pub fn paint_halo(
    painter: &Painter,
    rect: Rect,
    radius_px: f32,
    color: Color32,
    width: f32,
    offset: f32,
) {
    if width <= 0.0 || color.a() == 0 {
        return;
    }
    let outer = rect.expand(offset + width);
    painter.rect_stroke(
        outer,
        radius(radius_px + offset + width),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
}

pub fn paint_check_mark(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(2.0_f32, color);
    let p1 = Pos2::new(rect.left() + 3.5, rect.center().y + 0.5);
    let p2 = Pos2::new(rect.left() + 6.5, rect.bottom() - 4.0);
    let p3 = Pos2::new(rect.right() - 3.5, rect.top() + 4.0);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn paint_chevron(painter: &Painter, center: Pos2, size: f32, color: Color32, open: bool) {
    let stroke = Stroke::new(1.5_f32, color);
    let dy = if open { -size * 0.25 } else { size * 0.25 };
    let left = Pos2::new(center.x - size * 0.45, center.y - dy);
    let mid = Pos2::new(center.x, center.y + dy);
    let right = Pos2::new(center.x + size * 0.45, center.y - dy);
    painter.line_segment([left, mid], stroke);
    painter.line_segment([mid, right], stroke);
}

pub fn control_padding(tokens: &Tokens, size: ControlSize) -> Vec2 {
    match size {
        ControlSize::Sm => Vec2::new(tokens.space.sm, 0.0),
        ControlSize::Md => Vec2::new(tokens.space.md, 0.0),
        ControlSize::Lg => Vec2::new(tokens.space.lg, 0.0),
    }
}

pub fn animate_color(ctx: &egui::Context, id: egui::Id, target: Color32, secs: f32) -> Color32 {
    crate::foundation::motion::animate_color(ctx, id, target, secs)
}

/// Paint input chrome from a resolved [`FieldPaint`]: optional halo, fill, border.
pub fn paint_field(painter: &Painter, rect: Rect, radius_px: f32, paint: &FieldPaint) {
    if let Some((halo, width, offset)) = paint.halo {
        paint_halo(painter, rect, radius_px, halo, width, offset);
    }
    paint_rounded(
        painter,
        rect,
        radius_px,
        paint.fill,
        paint.border,
        paint.border_width,
    );
}

fn paint_button_chrome(ui: &egui::Ui, chrome: &ButtonChrome<'_>, medium_weight: bool) {
    let painter = ui.painter().with_clip_rect(chrome.rect.expand(6.0));
    paint_rounded(
        &painter,
        chrome.paint_rect,
        chrome.tokens.radius.md,
        chrome.fill.linear_multiply(chrome.paint.opacity),
        chrome.border,
        chrome.paint.border_width,
    );
    let icon_center = chrome.paint_rect.left_center() + Vec2::new(chrome.pad_x + 6.0, 0.0);
    if chrome.load_t > 0.02 {
        paint_spinner(
            ui,
            icon_center,
            6.0,
            chrome.paint.text.linear_multiply(chrome.load_t),
        );
    }
    if chrome.done_t > 0.02 {
        let mark = Rect::from_center_size(icon_center, Vec2::new(12.0, 12.0) * chrome.done_t);
        paint_check_mark(
            &painter,
            mark,
            chrome.paint.text.linear_multiply(chrome.done_t.min(1.0)),
        );
    }
    let text_shift = 8.0 * chrome.load_t.max(chrome.done_t);
    let text_pos = chrome.paint_rect.center() + Vec2::new(text_shift, 0.0);
    let mut text_color = chrome.paint.text;
    if chrome.paint.opacity < 1.0 {
        text_color = text_color.linear_multiply(chrome.paint.opacity);
    }
    painter.text(
        text_pos,
        egui::Align2::CENTER_CENTER,
        chrome.text,
        egui::FontId::proportional(chrome.font_size),
        text_color,
    );
    if medium_weight {
        painter.text(
            text_pos + Vec2::new(0.4, 0.0),
            egui::Align2::CENTER_CENTER,
            chrome.text,
            egui::FontId::proportional(chrome.font_size),
            text_color.linear_multiply(0.35),
        );
    }
}

fn paint_spinner(ui: &egui::Ui, center: Pos2, radius: f32, color: Color32) {
    let reduced = crate::foundation::motion::reduced_motion(ui.ctx());
    let t = if reduced {
        0.0
    } else {
        ui.input(|i| i.time) as f32
    };
    let start = t * 6.0;
    let n = 12;
    for i in 0..n {
        let a0 = start + (i as f32) * std::f32::consts::TAU / n as f32;
        let a1 = start + ((i + 1) as f32) * std::f32::consts::TAU / n as f32;
        let p0 = center + Vec2::new(a0.cos(), a0.sin()) * radius;
        let p1 = center + Vec2::new(a1.cos(), a1.sin()) * radius;
        let alpha = ((i as f32) / n as f32 * 255.0) as u8;
        ui.painter().line_segment(
            [p0, p1],
            Stroke::new(1.6_f32, color.linear_multiply(alpha as f32 / 255.0)),
        );
    }
    if !reduced {
        ui.ctx().request_repaint();
    }
}

fn paint_checkbox_chrome(ui: &egui::Ui, chrome: &CheckboxChrome<'_>) {
    paint_rounded(
        ui.painter(),
        chrome.box_rect,
        chrome.tokens.radius.sm,
        chrome.fill,
        chrome.border,
        chrome.border_width,
    );
    if chrome.visual.indeterminate {
        let y = chrome.box_rect.center().y;
        ui.painter().line_segment(
            [
                Pos2::new(chrome.box_rect.left() + 4.0, y),
                Pos2::new(chrome.box_rect.right() - 4.0, y),
            ],
            Stroke::new(2.0_f32, chrome.tokens.color.on_brand),
        );
    } else if chrome.visual.checked {
        let glyph = if chrome.visual.enabled {
            chrome.tokens.color.on_brand
        } else {
            chrome.tokens.color.fg_disabled
        };
        paint_check_mark(ui.painter(), chrome.box_rect, glyph);
    }
    ui.painter().text(
        Pos2::new(
            chrome.box_rect.right() + chrome.tokens.space.sm,
            chrome.rect.center().y,
        ),
        egui::Align2::LEFT_CENTER,
        chrome.text,
        egui::FontId::proportional(chrome.tokens.font.sm),
        if chrome.visual.enabled {
            chrome.tokens.color.fg
        } else {
            chrome.tokens.color.fg_disabled
        },
    );
}

fn paint_radio_chrome(ui: &egui::Ui, chrome: &RadioChrome<'_>, dot_size: f32) {
    ui.painter().circle_filled(
        chrome.circle.center(),
        chrome.circle.width() / 2.0,
        chrome.style.fill,
    );
    if chrome.style.border_width > 0.0 {
        ui.painter().circle_stroke(
            chrome.circle.center(),
            chrome.circle.width() / 2.0,
            Stroke::new(chrome.style.border_width, chrome.style.border),
        );
    }
    if chrome.visual.checked {
        ui.painter()
            .circle_filled(chrome.circle.center(), dot_size / 2.0, chrome.style.dot);
    }
    ui.painter().text(
        Pos2::new(
            chrome.circle.right() + chrome.tokens.space.sm,
            chrome.rect.center().y,
        ),
        egui::Align2::LEFT_CENTER,
        chrome.text,
        egui::FontId::proportional(chrome.tokens.font.sm),
        if chrome.enabled {
            chrome.tokens.color.fg
        } else {
            chrome.tokens.color.fg_disabled
        },
    );
}

fn paint_switch_chrome(ui: &egui::Ui, chrome: &SwitchChrome<'_>) {
    let track_h = chrome.track_rect.height();
    ui.painter()
        .rect_filled(chrome.track_rect, radius(track_h / 2.0), chrome.track);
    if chrome.knob_t < 0.5 {
        ui.painter().rect_stroke(
            chrome.track_rect,
            radius(track_h / 2.0),
            Stroke::new(
                1.0_f32,
                if chrome.hovered {
                    chrome.tokens.color.border_strong
                } else {
                    chrome.tokens.color.border
                },
            ),
            StrokeKind::Inside,
        );
    }
    let knob = 16.0;
    let inset = 2.0;
    let travel = chrome.track_rect.width() - knob - inset * 2.0;
    let x = chrome.track_rect.left() + inset + chrome.knob_t.clamp(-0.08, 1.08) * travel;
    let knob_rect = Rect::from_min_size(
        Pos2::new(x, chrome.track_rect.center().y - knob / 2.0),
        Vec2::new(knob, knob),
    );
    ui.painter().rect_filled(
        knob_rect,
        radius(knob / 2.0),
        if chrome.enabled {
            chrome.tokens.color.bg_elevated
        } else {
            chrome.tokens.color.bg_subtle
        },
    );
    if !chrome.text.is_empty() {
        ui.painter().text(
            Pos2::new(
                chrome.track_rect.right() + chrome.tokens.space.sm,
                chrome.rect.center().y,
            ),
            egui::Align2::LEFT_CENTER,
            chrome.text,
            egui::FontId::proportional(chrome.tokens.font.sm),
            if chrome.enabled {
                chrome.tokens.color.fg
            } else {
                chrome.tokens.color.fg_disabled
            },
        );
    }
}

/// Fill and text colors for badges, tags, and alerts.
pub fn intent_colors(tokens: &Tokens, intent: crate::contract::Intent) -> (Color32, Color32) {
    match intent {
        crate::contract::Intent::Neutral => (tokens.color.bg_sunken, tokens.color.fg_secondary),
        crate::contract::Intent::Info => (tokens.color.info_subtle, tokens.color.info),
        crate::contract::Intent::Success => (tokens.color.success_subtle, tokens.color.success),
        crate::contract::Intent::Warning => (tokens.color.warning_subtle, tokens.color.warning),
        crate::contract::Intent::Danger => (tokens.color.danger_subtle, tokens.color.danger),
    }
}
