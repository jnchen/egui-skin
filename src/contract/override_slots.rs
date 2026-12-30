//! Partial and full style-slot replacement.
//!
//! [`SlotOverride`] is a builder of optional closures. Each closure receives
//! the current slot implementation, so a partial override can reuse the
//! previous decision and change only what it needs. Any decision left unset
//! keeps the current slot implementation.

use std::sync::Arc;

use egui::{Color32, Painter, Rect, Ui};

use crate::foundation::tokens::Tokens;

use super::slots::{
    ButtonChrome, ButtonPaint, ButtonVisual, CheckboxChrome, FieldChrome, FieldPaint, FieldVisual,
    RadioChrome, RadioStyle, StyleSlots, SwitchChrome, ToggleVisual,
};

type ButtonPaintFn =
    Arc<dyn Fn(&dyn StyleSlots, &Tokens, ButtonVisual) -> ButtonPaint + Send + Sync>;
type FieldPaintFn = Arc<dyn Fn(&dyn StyleSlots, &Tokens, FieldVisual) -> FieldPaint + Send + Sync>;
type CheckboxFillFn =
    Arc<dyn Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> (Color32, Color32, f32) + Send + Sync>;
type RadioStyleFn = Arc<dyn Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> RadioStyle + Send + Sync>;
type SwitchTrackFn = Arc<dyn Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> Color32 + Send + Sync>;
type TabIndicatorFn = Arc<dyn Fn(&dyn StyleSlots, &Tokens) -> (Color32, f32) + Send + Sync>;
type OverlayFillFn = Arc<dyn Fn(&dyn StyleSlots, &Tokens) -> Color32 + Send + Sync>;
type FlagFn = Arc<dyn Fn(&dyn StyleSlots) -> bool + Send + Sync>;
type SizeFn = Arc<dyn Fn(&dyn StyleSlots) -> f32 + Send + Sync>;
type PaintButtonFn = Arc<dyn Fn(&dyn StyleSlots, &Ui, &ButtonChrome<'_>) + Send + Sync>;
type PaintFieldFn = Arc<dyn Fn(&dyn StyleSlots, &Painter, &FieldChrome<'_>) + Send + Sync>;
type PaintCheckboxFn = Arc<dyn Fn(&dyn StyleSlots, &Ui, &CheckboxChrome<'_>) + Send + Sync>;
type PaintRadioFn = Arc<dyn Fn(&dyn StyleSlots, &Ui, &RadioChrome<'_>) + Send + Sync>;
type PaintSwitchFn = Arc<dyn Fn(&dyn StyleSlots, &Ui, &SwitchChrome<'_>) + Send + Sync>;
type PaintTabFn = Arc<dyn Fn(&dyn StyleSlots, &Painter, Rect, Color32, f32) + Send + Sync>;
type PaintOverlayFn =
    Arc<dyn Fn(&dyn StyleSlots, &Painter, Rect, &Tokens, Color32, Color32, f32) + Send + Sync>;

/// Partial appearance override. Unspecified decisions keep the current slots.
#[derive(Clone, Default)]
pub struct SlotOverride {
    button_paint: Option<ButtonPaintFn>,
    field_paint: Option<FieldPaintFn>,
    checkbox_fill: Option<CheckboxFillFn>,
    radio_style: Option<RadioStyleFn>,
    switch_track: Option<SwitchTrackFn>,
    tab_indicator: Option<TabIndicatorFn>,
    overlay_fill: Option<OverlayFillFn>,
    button_uses_medium_weight: Option<FlagFn>,
    radio_dot_size: Option<SizeFn>,
    paint_button: Option<PaintButtonFn>,
    paint_field: Option<PaintFieldFn>,
    paint_checkbox: Option<PaintCheckboxFn>,
    paint_radio: Option<PaintRadioFn>,
    paint_switch: Option<PaintSwitchFn>,
    paint_tab_indicator: Option<PaintTabFn>,
    paint_overlay: Option<PaintOverlayFn>,
}

impl SlotOverride {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.button_paint.is_none()
            && self.field_paint.is_none()
            && self.checkbox_fill.is_none()
            && self.radio_style.is_none()
            && self.switch_track.is_none()
            && self.tab_indicator.is_none()
            && self.overlay_fill.is_none()
            && self.button_uses_medium_weight.is_none()
            && self.radio_dot_size.is_none()
            && self.paint_button.is_none()
            && self.paint_field.is_none()
            && self.paint_checkbox.is_none()
            && self.paint_radio.is_none()
            && self.paint_switch.is_none()
            && self.paint_tab_indicator.is_none()
            && self.paint_overlay.is_none()
    }

    /// Keep unspecified decisions from `self` and replace the decisions named
    /// by `other`. Repeated installs of the same methods stay one layer.
    pub(crate) fn merge(&mut self, other: Self) {
        if other.button_paint.is_some() {
            self.button_paint = other.button_paint;
        }
        if other.field_paint.is_some() {
            self.field_paint = other.field_paint;
        }
        if other.checkbox_fill.is_some() {
            self.checkbox_fill = other.checkbox_fill;
        }
        if other.radio_style.is_some() {
            self.radio_style = other.radio_style;
        }
        if other.switch_track.is_some() {
            self.switch_track = other.switch_track;
        }
        if other.tab_indicator.is_some() {
            self.tab_indicator = other.tab_indicator;
        }
        if other.overlay_fill.is_some() {
            self.overlay_fill = other.overlay_fill;
        }
        if other.button_uses_medium_weight.is_some() {
            self.button_uses_medium_weight = other.button_uses_medium_weight;
        }
        if other.radio_dot_size.is_some() {
            self.radio_dot_size = other.radio_dot_size;
        }
        if other.paint_button.is_some() {
            self.paint_button = other.paint_button;
        }
        if other.paint_field.is_some() {
            self.paint_field = other.paint_field;
        }
        if other.paint_checkbox.is_some() {
            self.paint_checkbox = other.paint_checkbox;
        }
        if other.paint_radio.is_some() {
            self.paint_radio = other.paint_radio;
        }
        if other.paint_switch.is_some() {
            self.paint_switch = other.paint_switch;
        }
        if other.paint_tab_indicator.is_some() {
            self.paint_tab_indicator = other.paint_tab_indicator;
        }
        if other.paint_overlay.is_some() {
            self.paint_overlay = other.paint_overlay;
        }
    }

    pub fn button_paint(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Tokens, ButtonVisual) -> ButtonPaint + Send + Sync + 'static,
    ) -> Self {
        self.button_paint = Some(Arc::new(paint));
        self
    }

    pub fn field_paint(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Tokens, FieldVisual) -> FieldPaint + Send + Sync + 'static,
    ) -> Self {
        self.field_paint = Some(Arc::new(paint));
        self
    }

    pub fn checkbox_fill(
        mut self,
        fill: impl Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> (Color32, Color32, f32)
            + Send
            + Sync
            + 'static,
    ) -> Self {
        self.checkbox_fill = Some(Arc::new(fill));
        self
    }

    pub fn radio_style(
        mut self,
        style: impl Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> RadioStyle + Send + Sync + 'static,
    ) -> Self {
        self.radio_style = Some(Arc::new(style));
        self
    }

    pub fn switch_track(
        mut self,
        track: impl Fn(&dyn StyleSlots, &Tokens, ToggleVisual) -> Color32 + Send + Sync + 'static,
    ) -> Self {
        self.switch_track = Some(Arc::new(track));
        self
    }

    pub fn tab_indicator(
        mut self,
        indicator: impl Fn(&dyn StyleSlots, &Tokens) -> (Color32, f32) + Send + Sync + 'static,
    ) -> Self {
        self.tab_indicator = Some(Arc::new(indicator));
        self
    }

    pub fn overlay_fill(
        mut self,
        fill: impl Fn(&dyn StyleSlots, &Tokens) -> Color32 + Send + Sync + 'static,
    ) -> Self {
        self.overlay_fill = Some(Arc::new(fill));
        self
    }

    pub fn button_uses_medium_weight(
        mut self,
        value: impl Fn(&dyn StyleSlots) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.button_uses_medium_weight = Some(Arc::new(value));
        self
    }

    pub fn radio_dot_size(
        mut self,
        size: impl Fn(&dyn StyleSlots) -> f32 + Send + Sync + 'static,
    ) -> Self {
        self.radio_dot_size = Some(Arc::new(size));
        self
    }

    pub fn paint_button(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Ui, &ButtonChrome<'_>) + Send + Sync + 'static,
    ) -> Self {
        self.paint_button = Some(Arc::new(paint));
        self
    }

    pub fn paint_field(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Painter, &FieldChrome<'_>) + Send + Sync + 'static,
    ) -> Self {
        self.paint_field = Some(Arc::new(paint));
        self
    }

    pub fn paint_checkbox(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Ui, &CheckboxChrome<'_>) + Send + Sync + 'static,
    ) -> Self {
        self.paint_checkbox = Some(Arc::new(paint));
        self
    }

    pub fn paint_radio(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Ui, &RadioChrome<'_>) + Send + Sync + 'static,
    ) -> Self {
        self.paint_radio = Some(Arc::new(paint));
        self
    }

    pub fn paint_switch(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Ui, &SwitchChrome<'_>) + Send + Sync + 'static,
    ) -> Self {
        self.paint_switch = Some(Arc::new(paint));
        self
    }

    pub fn paint_tab_indicator(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Painter, Rect, Color32, f32) + Send + Sync + 'static,
    ) -> Self {
        self.paint_tab_indicator = Some(Arc::new(paint));
        self
    }

    pub fn paint_overlay(
        mut self,
        paint: impl Fn(&dyn StyleSlots, &Painter, Rect, &Tokens, Color32, Color32, f32)
            + Send
            + Sync
            + 'static,
    ) -> Self {
        self.paint_overlay = Some(Arc::new(paint));
        self
    }
}

/// Wraps the base slots and replaces only the decisions in [`SlotOverride`].
#[derive(Clone)]
pub(crate) struct OverriddenSlots {
    base: Arc<dyn StyleSlots>,
    patch: SlotOverride,
}

impl OverriddenSlots {
    pub(crate) fn new(base: Arc<dyn StyleSlots>, patch: SlotOverride) -> Self {
        Self { base, patch }
    }
}

pub(crate) fn compose_slots(base: Arc<dyn StyleSlots>, patch: SlotOverride) -> Arc<dyn StyleSlots> {
    if patch.is_empty() {
        base
    } else {
        Arc::new(OverriddenSlots::new(base, patch))
    }
}

impl StyleSlots for OverriddenSlots {
    fn button_paint(&self, tokens: &Tokens, visual: ButtonVisual) -> ButtonPaint {
        match &self.patch.button_paint {
            Some(paint) => paint(self.base.as_ref(), tokens, visual),
            None => self.base.button_paint(tokens, visual),
        }
    }

    fn field_paint(&self, tokens: &Tokens, visual: FieldVisual) -> FieldPaint {
        match &self.patch.field_paint {
            Some(paint) => paint(self.base.as_ref(), tokens, visual),
            None => self.base.field_paint(tokens, visual),
        }
    }

    fn checkbox_fill(&self, tokens: &Tokens, visual: ToggleVisual) -> (Color32, Color32, f32) {
        match &self.patch.checkbox_fill {
            Some(fill) => fill(self.base.as_ref(), tokens, visual),
            None => self.base.checkbox_fill(tokens, visual),
        }
    }

    fn radio_style(&self, tokens: &Tokens, visual: ToggleVisual) -> RadioStyle {
        match &self.patch.radio_style {
            Some(style) => style(self.base.as_ref(), tokens, visual),
            None => self.base.radio_style(tokens, visual),
        }
    }

    fn switch_track(&self, tokens: &Tokens, visual: ToggleVisual) -> Color32 {
        match &self.patch.switch_track {
            Some(track) => track(self.base.as_ref(), tokens, visual),
            None => self.base.switch_track(tokens, visual),
        }
    }

    fn tab_indicator(&self, tokens: &Tokens) -> (Color32, f32) {
        match &self.patch.tab_indicator {
            Some(indicator) => indicator(self.base.as_ref(), tokens),
            None => self.base.tab_indicator(tokens),
        }
    }

    fn overlay_fill(&self, tokens: &Tokens) -> Color32 {
        match &self.patch.overlay_fill {
            Some(fill) => fill(self.base.as_ref(), tokens),
            None => self.base.overlay_fill(tokens),
        }
    }

    fn button_uses_medium_weight(&self) -> bool {
        match &self.patch.button_uses_medium_weight {
            Some(value) => value(self.base.as_ref()),
            None => self.base.button_uses_medium_weight(),
        }
    }

    fn radio_dot_size(&self) -> f32 {
        match &self.patch.radio_dot_size {
            Some(size) => size(self.base.as_ref()),
            None => self.base.radio_dot_size(),
        }
    }

    fn paint_button(&self, ui: &Ui, chrome: &ButtonChrome<'_>) {
        match &self.patch.paint_button {
            Some(paint) => paint(self.base.as_ref(), ui, chrome),
            None => self.base.paint_button(ui, chrome),
        }
    }

    fn paint_field(&self, painter: &Painter, chrome: &FieldChrome<'_>) {
        match &self.patch.paint_field {
            Some(paint) => paint(self.base.as_ref(), painter, chrome),
            None => self.base.paint_field(painter, chrome),
        }
    }

    fn paint_checkbox(&self, ui: &Ui, chrome: &CheckboxChrome<'_>) {
        match &self.patch.paint_checkbox {
            Some(paint) => paint(self.base.as_ref(), ui, chrome),
            None => self.base.paint_checkbox(ui, chrome),
        }
    }

    fn paint_radio(&self, ui: &Ui, chrome: &RadioChrome<'_>) {
        match &self.patch.paint_radio {
            Some(paint) => paint(self.base.as_ref(), ui, chrome),
            None => self.base.paint_radio(ui, chrome),
        }
    }

    fn paint_switch(&self, ui: &Ui, chrome: &SwitchChrome<'_>) {
        match &self.patch.paint_switch {
            Some(paint) => paint(self.base.as_ref(), ui, chrome),
            None => self.base.paint_switch(ui, chrome),
        }
    }

    fn paint_tab_indicator(&self, painter: &Painter, rect: Rect, color: Color32, thickness: f32) {
        match &self.patch.paint_tab_indicator {
            Some(paint) => paint(self.base.as_ref(), painter, rect, color, thickness),
            None => self
                .base
                .paint_tab_indicator(painter, rect, color, thickness),
        }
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
        match &self.patch.paint_overlay {
            Some(paint) => paint(
                self.base.as_ref(),
                painter,
                rect,
                tokens,
                fill,
                border,
                radius,
            ),
            None => self
                .base
                .paint_overlay(painter, rect, tokens, fill, border, radius),
        }
    }
}
