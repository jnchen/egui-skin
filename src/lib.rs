//! egui-skin — a pure-Rust design system for [`egui`], modeled after QSkin.
//!
//! Three layers, matching QSkin:
//!
//! 1. **Foundation** — tokens, focus ring, typography, CJK fonts. UI-agnostic.
//! 2. **Style contract** — controls own state and interaction; appearance
//!    goes through replaceable slots.
//! 3. **Themes** — TDesign, Ant Design, Arco Design, and shadcn, each in
//!    light and dark. Hot-switch at runtime with zero widget code changes.
//!
//! Leaf widgets implement [`egui::Widget`], so callers use `ui.add(...)`.
//! [`Card`] and [`GlassPanel`] wrap children with `show`. [`Tooltip`] and
//! [`Popover`] stay anchored to an existing [`egui::Response`].
//!
//! Keyboard focus rings are tracked inside the library. Hosts do not call a
//! per-frame hook.
//!
//! Application-drawn controls use [`style`]: tokens, slots, field-state
//! resolution, and paint helpers.
//!
//! ```ignore
//! egui_skin::apply_theme(ctx, ThemeId::Shadcn, Mode::Light);
//! ui.add(egui_skin::Button::primary("保存"));
//! ```

mod contract;
mod foundation;
mod themes;

pub mod style;
pub mod theme;

pub use contract::{
    array_move, Alert, Badge, Button, ButtonVariant, Card, Checkbox, Choice, ControlSize,
    CopyButton, Divider, GlassPanel, Input, Intent, Kbd, NumberFlow, Popover, Progress, Radio,
    RadioGroup, Segmented, Select, SlotOverride, SortableList, SortableRow, Switch, Tabs, Tag,
    TextArea, Tooltip,
};
pub use foundation::{
    apply_theme, body, caption, clear_style_overrides, current_mode, current_theme_id,
    current_tokens, heading, heading_enter, install_cjk_fonts, install_slot_override,
    install_slots, install_tokens, painted_tokens, reduced_motion, set_mode, set_reduced_motion,
    toggle_mode, update_tokens, Mode, ThemeId, Tokens,
};
pub use style::{
    current_slots, focus_visible, intent_colors, paint_field, paint_focus_ring, paint_halo,
    paint_rounded, resolve_field_state, ButtonPaint, ButtonVisual, FieldPaint, FieldState,
    FieldVisual, StyleSlots, ToggleVisual,
};
pub use themes::all_themes;
