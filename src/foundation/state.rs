//! Interaction-state resolution shared by every field-like control.
//!
//! Priority is a QSkin invariant: **error > focus > hover > normal**.
//! Disabled is orthogonal and applied by the painter after the visual
//! state is chosen; an erroring field stays red even when unfocused.

/// Visual state of an input-like control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldState {
    Normal,
    Hover,
    Focus,
    Error,
    Disabled,
}

/// Resolve field chrome. Error wins over every other interactive state.
pub fn resolve_field_state(error: bool, enabled: bool, focused: bool, hovered: bool) -> FieldState {
    if error {
        FieldState::Error
    } else if !enabled {
        FieldState::Disabled
    } else if focused {
        FieldState::Focus
    } else if hovered {
        FieldState::Hover
    } else {
        FieldState::Normal
    }
}

/// Rank used by tests: higher number wins.
#[allow(dead_code)]
pub fn field_state_priority(state: FieldState) -> u8 {
    match state {
        FieldState::Error => 4,
        FieldState::Focus => 3,
        FieldState::Hover => 2,
        FieldState::Normal | FieldState::Disabled => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_beats_focus_and_hover() {
        assert_eq!(
            resolve_field_state(true, true, true, true),
            FieldState::Error
        );
        assert_eq!(
            resolve_field_state(true, false, true, true),
            FieldState::Error
        );
    }

    #[test]
    fn focus_beats_hover() {
        assert_eq!(
            resolve_field_state(false, true, true, true),
            FieldState::Focus
        );
    }

    #[test]
    fn hover_beats_normal() {
        assert_eq!(
            resolve_field_state(false, true, false, true),
            FieldState::Hover
        );
        assert_eq!(
            resolve_field_state(false, true, false, false),
            FieldState::Normal
        );
    }

    #[test]
    fn priority_order() {
        assert!(field_state_priority(FieldState::Error) > field_state_priority(FieldState::Focus));
        assert!(field_state_priority(FieldState::Focus) > field_state_priority(FieldState::Hover));
        assert!(field_state_priority(FieldState::Hover) > field_state_priority(FieldState::Normal));
    }
}
