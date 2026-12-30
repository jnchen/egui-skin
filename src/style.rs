//! Customization API for drawing and restyling on top of egui-skin.
//!
//! Use this module when the built-in widgets are not enough. Read the
//! active tokens and style slots, paint chrome with the same helpers the
//! library uses, or install tokens and slots so built-in widgets follow a
//! custom appearance.
//!
//! [`SlotOverride`] replaces only the decisions it names. Unspecified
//! decisions keep the current implementation. Distinct decisions compose.
//! Installing the same decisions again replaces those closures and does not
//! nest another wrapper, so a host can call [`install_slot_override`] every
//! frame. The same [`install_tokens`] value is a no-op and does not restart a
//! transition. Calling [`crate::apply_theme`] every frame with the same
//! language and mode leaves an installed override in place. A real language
//! or mode change restores that theme.
//!
//! ```ignore
//! use egui_skin::style::{
//!     current_slots, focus_visible, install_slot_override, paint_field, paint_focus_ring,
//!     painted_tokens, FieldVisual, SlotOverride,
//! };
//!
//! install_slot_override(
//!     ui.ctx(),
//!     SlotOverride::new().field_paint(|base, tokens, visual| {
//!         let mut paint = base.field_paint(tokens, visual);
//!         paint.border = tokens.color.brand;
//!         paint
//!     }),
//! );
//!
//! let tokens = painted_tokens(ui.ctx());
//! let slots = current_slots(ui.ctx());
//! let paint = slots.field_paint(
//!     &tokens,
//!     FieldVisual {
//!         hovered: true,
//!         focused: false,
//!         enabled: true,
//!         error: false,
//!     },
//! );
//! let rect = ui.allocate_space(egui::vec2(220.0, tokens.size.control_md)).1;
//! paint_field(ui.painter(), rect, tokens.radius.md, &paint);
//! paint_focus_ring(
//!     ui.painter(),
//!     rect,
//!     tokens.radius.md,
//!     &tokens,
//!     focus_visible(ui.ctx(), false),
//! );
//! ```

pub use crate::contract::slots::{
    control_padding, intent_colors, paint_check_mark, paint_chevron, paint_field, paint_halo,
    paint_rounded, radius, ButtonPaint, ButtonVisual, FieldPaint, FieldVisual, RadioStyle,
    StyleSlots, SwitchChrome, ToggleVisual,
};
pub use crate::contract::slots::{ButtonChrome, CheckboxChrome, FieldChrome, RadioChrome};
pub use crate::contract::SlotOverride;
pub use crate::foundation::focus::{focus_visible, paint_focus_ring, paint_focus_ring_color};
pub use crate::foundation::motion::painted_tokens;
pub use crate::foundation::state::{resolve_field_state, FieldState};
pub use crate::foundation::theme::{
    clear_style_overrides, current_slots, current_tokens, install_slot_override, install_slots,
    install_slots_arc, install_tokens, update_tokens,
};
pub use crate::foundation::tokens::Tokens;
