//! Runtime motion: eased tweens, springs, theme cross-fade, reduced motion.
//!
//! egui 0.31 does not expose an OS reduced-motion preference, so the library
//! keeps its own setting. Hosts (or the gallery) call [`set_reduced_motion`].

use egui::{Color32, Context, Id, Pos2, Rect, Vec2};

use super::bezier::CubicBezier;
use super::color::lerp;
use super::spring::{Spring, SpringState};
use super::theme::current_tokens;
use super::tokens::{ColorTokens, Tokens};

fn reduced_id() -> Id {
    Id::new("egui_skin_reduced_motion")
}

/// Disable nonessential animation for this context.
pub fn set_reduced_motion(ctx: &Context, reduced: bool) {
    let changed = ctx.data_mut(|d| {
        let prev = d.get_temp::<bool>(reduced_id()).unwrap_or(false);
        if prev == reduced {
            false
        } else {
            d.insert_temp(reduced_id(), reduced);
            true
        }
    });
    if changed {
        ctx.request_repaint();
        if reduced {
            ctx.style_mut(|s| s.animation_time = 0.0);
            ctx.data_mut(|d| d.remove::<ThemeFade>(fade_id()));
        } else {
            let secs = current_tokens(ctx).motion.fast_secs();
            ctx.style_mut(|s| s.animation_time = secs);
        }
    }
}

pub fn reduced_motion(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(reduced_id()).unwrap_or(false))
}

fn dt(ctx: &Context) -> f32 {
    ctx.input(|i| i.stable_dt).clamp(0.0, 0.05)
}

fn now(ctx: &Context) -> f64 {
    ctx.input(|i| i.time)
}

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: f64,
    duration: f32,
}

/// Ease `id` toward `target` using the active theme curve and `duration` seconds.
pub fn animate_f32(ctx: &Context, id: Id, target: f32, duration: f32) -> f32 {
    if reduced_motion(ctx) || duration <= 0.0 {
        let time = now(ctx);
        ctx.data_mut(|d| {
            d.insert_temp(
                id,
                Tween {
                    from: target,
                    to: target,
                    start: time,
                    duration: 0.0,
                },
            )
        });
        return target;
    }
    let curve = current_tokens(ctx).motion.curve;
    let time = now(ctx);
    let mut tween = ctx.data(|d| d.get_temp::<Tween>(id)).unwrap_or(Tween {
        from: target,
        to: target,
        start: time,
        duration,
    });
    if (tween.to - target).abs() > f32::EPSILON {
        let current = tween_value(&tween, time, curve);
        tween = Tween {
            from: current,
            to: target,
            start: time,
            duration,
        };
    }
    let value = tween_value(&tween, time, curve);
    ctx.data_mut(|d| d.insert_temp(id, tween));
    if (value - target).abs() > 0.001 {
        ctx.request_repaint();
    }
    value
}

fn tween_value(tween: &Tween, time: f64, curve: CubicBezier) -> f32 {
    if tween.duration <= 0.0 {
        return tween.to;
    }
    let t = ((time - tween.start) as f32 / tween.duration).clamp(0.0, 1.0);
    let e = curve.ease(t);
    tween.from + (tween.to - tween.from) * e
}

/// Spring `id` toward `target`. Used for layout slides and switch thumbs.
pub fn spring_f32(ctx: &Context, id: Id, target: f32, spring: Spring) -> f32 {
    if reduced_motion(ctx) {
        ctx.data_mut(|d| d.insert_temp(id, SpringState::at(target)));
        return target;
    }
    let mut state = ctx
        .data(|d| d.get_temp::<SpringState>(id))
        .unwrap_or_else(|| SpringState::at(target));
    let moving = state.step(target, dt(ctx), spring);
    ctx.data_mut(|d| d.insert_temp(id, state));
    if moving {
        ctx.request_repaint();
    }
    state.value
}

pub fn spring_vec2(ctx: &Context, id: Id, target: Vec2, spring: Spring) -> Vec2 {
    Vec2::new(
        spring_f32(ctx, id.with("x"), target.x, spring),
        spring_f32(ctx, id.with("y"), target.y, spring),
    )
}

pub fn spring_rect(ctx: &Context, id: Id, target: Rect, spring: Spring) -> Rect {
    let min = spring_vec2(ctx, id.with("min"), target.min.to_vec2(), spring);
    let size = spring_vec2(ctx, id.with("size"), target.size(), spring);
    Rect::from_min_size(Pos2::new(min.x, min.y), size)
}

#[derive(Clone, Copy)]
struct ColorTween {
    from: Color32,
    to: Color32,
    start: f64,
    duration: f32,
}

/// Eased color tween. Honors reduced motion.
pub fn animate_color(ctx: &Context, id: Id, target: Color32, duration: f32) -> Color32 {
    if reduced_motion(ctx) || duration <= 0.0 {
        ctx.data_mut(|d| {
            d.insert_temp(id, target);
            d.remove::<ColorTween>(id.with("ct"));
        });
        return target;
    }
    let time = now(ctx);
    let mut tw = ctx
        .data(|d| d.get_temp::<ColorTween>(id.with("ct")))
        .unwrap_or(ColorTween {
            from: target,
            to: target,
            start: time,
            duration,
        });
    if tw.to != target {
        let current = color_tween_value(ctx, &tw, time);
        tw = ColorTween {
            from: current,
            to: target,
            start: time,
            duration,
        };
    }
    let value = color_tween_value(ctx, &tw, time);
    ctx.data_mut(|d| {
        d.insert_temp(id.with("ct"), tw);
        d.insert_temp(id, value);
    });
    if value != target {
        ctx.request_repaint();
    }
    value
}

fn color_tween_value(ctx: &Context, tw: &ColorTween, time: f64) -> Color32 {
    if tw.duration <= 0.0 {
        return tw.to;
    }
    let t = ((time - tw.start) as f32 / tw.duration).clamp(0.0, 1.0);
    let e = current_tokens(ctx).motion.curve.ease(t);
    lerp(tw.from, tw.to, e)
}

#[derive(Clone, Copy)]
struct ThemeFade {
    from: Tokens,
    start: f64,
    duration: f32,
}

fn fade_id() -> Id {
    Id::new("egui_skin_theme_fade")
}

/// Start a color cross-fade when the design language or mode changes.
pub fn begin_theme_transition(ctx: &Context, from: Tokens, to: Tokens) {
    if reduced_motion(ctx) {
        ctx.data_mut(|d| d.remove::<ThemeFade>(fade_id()));
        return;
    }
    let duration = to.motion.slow_secs();
    let start = now(ctx);
    ctx.data_mut(|d| {
        d.insert_temp(
            fade_id(),
            ThemeFade {
                from,
                start,
                duration,
            },
        )
    });
    ctx.request_repaint();
}

/// Tokens used for painting. Layout metrics stay on the target theme;
/// colors cross-fade after a theme or mode switch.
pub fn painted_tokens(ctx: &Context) -> Tokens {
    crate::foundation::focus::track_focus_modality(ctx);
    let target = current_tokens(ctx);
    if reduced_motion(ctx) {
        return target;
    }
    let Some(fade) = ctx.data(|d| d.get_temp::<ThemeFade>(fade_id())) else {
        return target;
    };
    let t = ((now(ctx) - fade.start) as f32 / fade.duration.max(0.001)).clamp(0.0, 1.0);
    if t >= 1.0 {
        ctx.data_mut(|d| d.remove::<ThemeFade>(fade_id()));
        return target;
    }
    ctx.request_repaint();
    let e = target.motion.curve.ease(t);
    let mut painted = target;
    painted.color = lerp_colors(fade.from.color, target.color, e);
    painted
}

fn lerp_colors(a: ColorTokens, b: ColorTokens, t: f32) -> ColorTokens {
    ColorTokens {
        bg: lerp(a.bg, b.bg, t),
        bg_subtle: lerp(a.bg_subtle, b.bg_subtle, t),
        bg_elevated: lerp(a.bg_elevated, b.bg_elevated, t),
        bg_sunken: lerp(a.bg_sunken, b.bg_sunken, t),
        fg: lerp(a.fg, b.fg, t),
        fg_secondary: lerp(a.fg_secondary, b.fg_secondary, t),
        fg_muted: lerp(a.fg_muted, b.fg_muted, t),
        fg_disabled: lerp(a.fg_disabled, b.fg_disabled, t),
        border: lerp(a.border, b.border, t),
        border_strong: lerp(a.border_strong, b.border_strong, t),
        divider: lerp(a.divider, b.divider, t),
        brand: lerp(a.brand, b.brand, t),
        brand_hover: lerp(a.brand_hover, b.brand_hover, t),
        brand_active: lerp(a.brand_active, b.brand_active, t),
        brand_subtle: lerp(a.brand_subtle, b.brand_subtle, t),
        on_brand: lerp(a.on_brand, b.on_brand, t),
        success: lerp(a.success, b.success, t),
        success_subtle: lerp(a.success_subtle, b.success_subtle, t),
        warning: lerp(a.warning, b.warning, t),
        warning_subtle: lerp(a.warning_subtle, b.warning_subtle, t),
        danger: lerp(a.danger, b.danger, t),
        danger_hover: lerp(a.danger_hover, b.danger_hover, t),
        danger_active: lerp(a.danger_active, b.danger_active, t),
        danger_subtle: lerp(a.danger_subtle, b.danger_subtle, t),
        info: lerp(a.info, b.info, t),
        info_subtle: lerp(a.info_subtle, b.info_subtle, t),
        focus: lerp(a.focus, b.focus, t),
        focus_halo: lerp(a.focus_halo, b.focus_halo, t),
        scrim: lerp(a.scrim, b.scrim, t),
        scrim_opacity: a.scrim_opacity + (b.scrim_opacity - a.scrim_opacity) * t,
        fill_hover: lerp(a.fill_hover, b.fill_hover, t),
        fill_active: lerp(a.fill_active, b.fill_active, t),
    }
}

/// Presence 0..1 for overlays that enter and leave.
pub fn animate_presence(ctx: &Context, id: Id, visible: bool, duration: f32) -> f32 {
    animate_f32(ctx, id, if visible { 1.0 } else { 0.0 }, duration)
}

/// First-show entrance: opacity 0→1 and a short upward settle.
/// Returns `(opacity, y_offset)`. Reduced motion snaps to the resting pose.
pub fn entrance(ctx: &Context, id: Id) -> (f32, f32) {
    if reduced_motion(ctx) {
        return (1.0, 0.0);
    }
    let start_id = id.with("entrance_start");
    let time = now(ctx);
    let start = ctx.data_mut(|d| {
        if let Some(s) = d.get_temp::<f64>(start_id) {
            s
        } else {
            d.insert_temp(start_id, time);
            time
        }
    });
    let duration = current_tokens(ctx).motion.slow_secs();
    let t = ((time - start) as f32 / duration.max(0.001)).clamp(0.0, 1.0);
    let e = current_tokens(ctx).motion.curve.ease(t);
    if t < 1.0 {
        ctx.request_repaint();
    }
    (e, (1.0 - e) * 8.0)
}

/// Multiply a color's alpha by `opacity` in 0..=1.
pub fn fade_color(color: Color32, opacity: f32) -> Color32 {
    color.linear_multiply(opacity.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::theme::{apply_theme, Mode, ThemeId};
    use egui::{vec2, Context, Pos2, RawInput, Rect};

    fn screen_at(time: f64) -> RawInput {
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            predicted_dt: 1.0 / 60.0,
            time: Some(time),
            ..Default::default()
        }
    }

    #[test]
    fn reduced_motion_snaps_tweens() {
        let ctx = Context::default();
        apply_theme(&ctx, ThemeId::TDesign, Mode::Light);
        let id = Id::new("snap");
        let _ = ctx.run(screen_at(0.0), |ctx| {
            let _ = animate_f32(ctx, id, 0.0, 0.32);
        });
        let _ = ctx.run(screen_at(0.0), |ctx| {
            let _ = animate_f32(ctx, id, 1.0, 0.32);
        });
        let mut mid = 0.0;
        let _ = ctx.run(screen_at(0.08), |ctx| {
            mid = animate_f32(ctx, id, 1.0, 0.32);
        });
        assert!(
            mid > 0.05 && mid < 0.95,
            "eased tween should still be in flight, got {mid}"
        );
        let _ = ctx.run(screen_at(0.09), |ctx| {
            set_reduced_motion(ctx, true);
            assert!(reduced_motion(ctx));
            mid = animate_f32(ctx, id, 1.0, 0.32);
        });
        assert_eq!(mid, 1.0);
    }
}
