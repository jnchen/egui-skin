//! Foundation: UI-agnostic tokens, focus, typography, fonts, layout, motion.

pub mod bezier;
pub mod color;
pub mod focus;
pub mod fonts;
pub mod layout;
pub mod motion;
pub mod spring;
pub mod state;
pub mod theme;
pub mod tokens;
pub mod typography;

pub use fonts::install_cjk_fonts;
pub use motion::{painted_tokens, reduced_motion, set_reduced_motion};
pub use theme::{
    apply_theme, clear_style_overrides, current_mode, current_theme_id, current_tokens,
    install_slot_override, install_slots, install_tokens, set_mode, toggle_mode, update_tokens,
    Mode, ThemeId,
};
pub use tokens::Tokens;
pub use typography::{body, caption, heading, heading_enter};
