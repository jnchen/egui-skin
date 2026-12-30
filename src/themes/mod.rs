//! Four design languages × light/dark. Tokens are pure data.

mod ant;
mod arco;
mod shadcn;
mod tdesign;

use crate::foundation::bezier::CubicBezier;
use crate::foundation::theme::{Mode, ThemeId};
use crate::foundation::tokens::Tokens;

pub fn tokens_for(id: ThemeId, mode: Mode) -> Tokens {
    let mut tokens = match (id, mode) {
        (ThemeId::TDesign, Mode::Light) => tdesign::light(),
        (ThemeId::TDesign, Mode::Dark) => tdesign::dark(),
        (ThemeId::AntDesign, Mode::Light) => ant::light(),
        (ThemeId::AntDesign, Mode::Dark) => ant::dark(),
        (ThemeId::ArcoDesign, Mode::Light) => arco::light(),
        (ThemeId::ArcoDesign, Mode::Dark) => arco::dark(),
        (ThemeId::Shadcn, Mode::Light) => shadcn::light(),
        (ThemeId::Shadcn, Mode::Dark) => shadcn::dark(),
    };
    tokens.motion.curve = match id {
        ThemeId::TDesign => CubicBezier::tdesign(),
        ThemeId::AntDesign => CubicBezier::ant(),
        ThemeId::ArcoDesign => CubicBezier::arco(),
        ThemeId::Shadcn => CubicBezier::shadcn(),
    };
    tokens
}

/// Every shipped theme combination, in gallery order.
pub fn all_themes() -> [(ThemeId, Mode, Tokens); 8] {
    [
        (
            ThemeId::TDesign,
            Mode::Light,
            tokens_for(ThemeId::TDesign, Mode::Light),
        ),
        (
            ThemeId::TDesign,
            Mode::Dark,
            tokens_for(ThemeId::TDesign, Mode::Dark),
        ),
        (
            ThemeId::AntDesign,
            Mode::Light,
            tokens_for(ThemeId::AntDesign, Mode::Light),
        ),
        (
            ThemeId::AntDesign,
            Mode::Dark,
            tokens_for(ThemeId::AntDesign, Mode::Dark),
        ),
        (
            ThemeId::ArcoDesign,
            Mode::Light,
            tokens_for(ThemeId::ArcoDesign, Mode::Light),
        ),
        (
            ThemeId::ArcoDesign,
            Mode::Dark,
            tokens_for(ThemeId::ArcoDesign, Mode::Dark),
        ),
        (
            ThemeId::Shadcn,
            Mode::Light,
            tokens_for(ThemeId::Shadcn, Mode::Light),
        ),
        (
            ThemeId::Shadcn,
            Mode::Dark,
            tokens_for(ThemeId::Shadcn, Mode::Dark),
        ),
    ]
}
