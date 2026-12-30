//! Complete token structs. Every theme fills every field; tests assert
//! completeness across all eight (language × mode) combinations.

use egui::Color32;

use super::bezier::CubicBezier;
use super::color::parse_hex;
use super::spring::Spring;

/// Semantic color tokens. Names follow QSkin / web design-system convention
/// (`bg` / `fg` / `brand`) rather than a toolkit palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorTokens {
    pub bg: Color32,
    pub bg_subtle: Color32,
    pub bg_elevated: Color32,
    pub bg_sunken: Color32,

    pub fg: Color32,
    pub fg_secondary: Color32,
    pub fg_muted: Color32,
    pub fg_disabled: Color32,

    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,

    pub brand: Color32,
    pub brand_hover: Color32,
    pub brand_active: Color32,
    pub brand_subtle: Color32,
    pub on_brand: Color32,

    pub success: Color32,
    pub success_subtle: Color32,
    pub warning: Color32,
    pub warning_subtle: Color32,
    pub danger: Color32,
    pub danger_hover: Color32,
    pub danger_active: Color32,
    pub danger_subtle: Color32,
    pub info: Color32,
    pub info_subtle: Color32,

    pub focus: Color32,
    pub focus_halo: Color32,
    pub scrim: Color32,
    pub scrim_opacity: f32,

    /// Arco gray-button hover / active fills. Other themes map these onto
    /// nearby neutrals so slot code can read them unconditionally.
    pub fill_hover: Color32,
    pub fill_active: Color32,
}

/// 4-pt spacing scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceTokens {
    pub none: f32,
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
    pub xxxl: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadiusTokens {
    pub none: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub full: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontTokens {
    pub family: &'static str,
    pub mono_family: &'static str,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub display: f32,
    pub weight_regular: u16,
    pub weight_medium: u16,
    pub weight_semibold: u16,
    pub weight_bold: u16,
    pub line_height_body: f32,
    pub line_height_heading: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeTokens {
    pub control_sm: f32,
    pub control_md: f32,
    pub control_lg: f32,
    pub icon_sm: f32,
    pub icon_md: f32,
    pub icon_lg: f32,
    pub focus_ring: f32,
    pub focus_offset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear,
    InCubic,
    OutCubic,
}

impl Easing {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::InCubic => t * t * t,
            Easing::OutCubic => {
                let u = 1.0 - t;
                1.0 - u * u * u
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionTokens {
    pub instant_ms: u32,
    pub fast_ms: u32,
    pub normal_ms: u32,
    pub slow_ms: u32,
    pub easing: Easing,
    pub easing_in: Easing,
    pub easing_out: Easing,
    /// CSS-style cubic bezier used by tweens. Themes override this curve.
    pub curve: CubicBezier,
    pub spring: Spring,
    pub spring_snappy: Spring,
    pub spring_layout: Spring,
}

/// One complete token set for a single language × mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub color: ColorTokens,
    pub space: SpaceTokens,
    pub radius: RadiusTokens,
    pub font: FontTokens,
    pub size: SizeTokens,
    pub motion: MotionTokens,
}

impl Tokens {
    /// Foundation defaults (QSkin Neutral). Themes overlay their own values.
    pub fn neutral_light() -> Self {
        Self {
            color: ColorTokens {
                bg: parse_hex("#FFFFFF"),
                bg_subtle: parse_hex("#F7F7FA"),
                bg_elevated: parse_hex("#FFFFFF"),
                bg_sunken: parse_hex("#F0F0F4"),
                fg: parse_hex("#18181D"),
                fg_secondary: parse_hex("#55555F"),
                fg_muted: parse_hex("#8A8A96"),
                fg_disabled: parse_hex("#B4B4BE"),
                border: parse_hex("#E2E2E9"),
                border_strong: parse_hex("#C6C6D0"),
                divider: parse_hex("#E2E2E9"),
                brand: parse_hex("#7C3AED"),
                brand_hover: parse_hex("#6D28D9"),
                brand_active: parse_hex("#5B21B6"),
                brand_subtle: parse_hex("#F3E8FF"),
                on_brand: parse_hex("#FFFFFF"),
                success: parse_hex("#16A34A"),
                success_subtle: parse_hex("#DCFCE7"),
                warning: parse_hex("#D97706"),
                warning_subtle: parse_hex("#FEF3C7"),
                danger: parse_hex("#DC2626"),
                danger_hover: parse_hex("#B91C1C"),
                danger_active: parse_hex("#991B1B"),
                danger_subtle: parse_hex("#FEE2E2"),
                info: parse_hex("#0284C7"),
                info_subtle: parse_hex("#E0F2FE"),
                focus: parse_hex("#7C3AED"),
                focus_halo: parse_hex("#7C3AED"),
                scrim: parse_hex("#0B0B10"),
                scrim_opacity: 0.40,
                fill_hover: parse_hex("#F7F7FA"),
                fill_active: parse_hex("#F0F0F4"),
            },
            space: SpaceTokens::four_pt(),
            radius: RadiusTokens {
                none: 0.0,
                sm: 2.0,
                md: 4.0,
                lg: 8.0,
                xl: 16.0,
                full: 999.0,
            },
            font: FontTokens::foundation("Inter", "JetBrains Mono"),
            size: SizeTokens::standard(),
            motion: MotionTokens::foundation(),
        }
    }

    pub fn neutral_dark() -> Self {
        let mut t = Self::neutral_light();
        t.color = ColorTokens {
            bg: parse_hex("#141419"),
            bg_subtle: parse_hex("#1C1C24"),
            bg_elevated: parse_hex("#23232C"),
            bg_sunken: parse_hex("#0F0F14"),
            fg: parse_hex("#F2F2F5"),
            fg_secondary: parse_hex("#A8A8B5"),
            fg_muted: parse_hex("#75757F"),
            fg_disabled: parse_hex("#4E4E58"),
            border: parse_hex("#2E2E39"),
            border_strong: parse_hex("#43434F"),
            divider: parse_hex("#2E2E39"),
            brand: parse_hex("#A855F7"),
            brand_hover: parse_hex("#C084FC"),
            brand_active: parse_hex("#9333EA"),
            brand_subtle: parse_hex("#2E1065"),
            on_brand: parse_hex("#FFFFFF"),
            success: parse_hex("#22C55E"),
            success_subtle: parse_hex("#0B3B22"),
            warning: parse_hex("#F59E0B"),
            warning_subtle: parse_hex("#3D2A05"),
            danger: parse_hex("#EF4444"),
            danger_hover: parse_hex("#F87171"),
            danger_active: parse_hex("#DC2626"),
            danger_subtle: parse_hex("#3D1215"),
            info: parse_hex("#38BDF8"),
            info_subtle: parse_hex("#082F44"),
            focus: parse_hex("#C084FC"),
            focus_halo: parse_hex("#C084FC"),
            scrim: parse_hex("#000000"),
            scrim_opacity: 0.55,
            fill_hover: parse_hex("#1C1C24"),
            fill_active: parse_hex("#0F0F14"),
        };
        t
    }
}

impl SpaceTokens {
    pub const fn four_pt() -> Self {
        Self {
            none: 0.0,
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            xxl: 32.0,
            xxxl: 48.0,
        }
    }
}

impl FontTokens {
    pub const fn foundation(family: &'static str, mono_family: &'static str) -> Self {
        Self {
            family,
            mono_family,
            xs: 12.0,
            sm: 14.0,
            md: 16.0,
            lg: 20.0,
            xl: 24.0,
            display: 32.0,
            weight_regular: 400,
            weight_medium: 500,
            weight_semibold: 600,
            weight_bold: 700,
            line_height_body: 1.5,
            line_height_heading: 1.25,
        }
    }
}

impl SizeTokens {
    pub const fn standard() -> Self {
        Self {
            control_sm: 24.0,
            control_md: 32.0,
            control_lg: 40.0,
            icon_sm: 16.0,
            icon_md: 20.0,
            icon_lg: 24.0,
            focus_ring: 2.0,
            focus_offset: 2.0,
        }
    }
}

impl MotionTokens {
    pub const fn foundation() -> Self {
        Self {
            instant_ms: 0,
            fast_ms: 120,
            normal_ms: 200,
            slow_ms: 320,
            easing: Easing::OutCubic,
            easing_in: Easing::InCubic,
            easing_out: Easing::OutCubic,
            curve: CubicBezier::css_ease_out(),
            spring: Spring::ui(),
            spring_snappy: Spring::snappy(),
            spring_layout: Spring::gentle(),
        }
    }

    pub fn fast_secs(self) -> f32 {
        self.fast_ms as f32 / 1000.0
    }

    pub fn normal_secs(self) -> f32 {
        self.normal_ms as f32 / 1000.0
    }

    pub fn slow_secs(self) -> f32 {
        self.slow_ms as f32 / 1000.0
    }
}

impl ColorTokens {
    /// Every color field is considered present when it is not fully
    /// transparent black *and* the struct was built from a theme table.
    /// Completeness is structural: this method exists so tests can walk
    /// a stable list of named slots.
    pub fn named_colors(&self) -> [(&'static str, Color32); 32] {
        [
            ("bg", self.bg),
            ("bgSubtle", self.bg_subtle),
            ("bgElevated", self.bg_elevated),
            ("bgSunken", self.bg_sunken),
            ("fg", self.fg),
            ("fgSecondary", self.fg_secondary),
            ("fgMuted", self.fg_muted),
            ("fgDisabled", self.fg_disabled),
            ("border", self.border),
            ("borderStrong", self.border_strong),
            ("divider", self.divider),
            ("brand", self.brand),
            ("brandHover", self.brand_hover),
            ("brandActive", self.brand_active),
            ("brandSubtle", self.brand_subtle),
            ("onBrand", self.on_brand),
            ("success", self.success),
            ("successSubtle", self.success_subtle),
            ("warning", self.warning),
            ("warningSubtle", self.warning_subtle),
            ("danger", self.danger),
            ("dangerHover", self.danger_hover),
            ("dangerActive", self.danger_active),
            ("dangerSubtle", self.danger_subtle),
            ("info", self.info),
            ("infoSubtle", self.info_subtle),
            ("focus", self.focus),
            ("focusHalo", self.focus_halo),
            ("scrim", self.scrim),
            ("fillHover", self.fill_hover),
            ("fillActive", self.fill_active),
            ("scrimOpacitySentinel", Color32::from_gray(1)),
        ]
    }
}
