//! Style contract: controls own state; slots own appearance.

pub(crate) mod override_slots;
pub mod slots;
pub mod widgets;

pub use override_slots::SlotOverride;

pub use widgets::*;

/// Visual weight of a button. Themes decide how each variant looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    Primary,
    Danger,
    Ghost,
    Text,
}

/// Control height ladder. Actual pixels come from `Tokens.size`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlSize {
    Sm,
    Md,
    Lg,
}

/// Semantic intent for alerts, tags, and badges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}
