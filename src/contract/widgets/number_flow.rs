//! Digit-by-digit rolling numbers, after the NumberFlow interaction idea.

use egui::{vec2, Align2, FontId, Response, Sense, Ui, Widget};

use crate::foundation::motion::{painted_tokens, reduced_motion, spring_f32};

#[derive(Clone)]
struct FlowState {
    value: f64,
    trend: i8,
    digits: Vec<f32>,
    /// Committed spring targets. Recomputed only when the value changes so a
    /// small overshoot cannot reverse a digit onto the long way around.
    targets: Vec<f32>,
}

pub struct NumberFlow {
    value: f64,
    decimals: usize,
    prefix: String,
    suffix: String,
}

impl NumberFlow {
    pub fn new(value: f64) -> Self {
        Self {
            value,
            decimals: 0,
            prefix: String::new(),
            suffix: String::new(),
        }
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    fn paint(self, ui: &mut Ui) -> Response {
        let tokens = painted_tokens(ui.ctx());
        let font = FontId::monospace(tokens.font.lg);
        let formatted = format_value(self.value, self.decimals);
        let chars: Vec<char> = formatted.chars().collect();
        let metrics = digit_metrics(ui, &font, tokens.color.fg);
        let digit_w = metrics.width;
        // Clip and roll by the ink box, not the taller font line box. A line-box
        // window lets the outgoing and incoming digits paint outside the number.
        let digit_h = metrics.height;
        let prefix_w = measure(ui, &self.prefix, tokens.font.sm);
        let suffix_w = measure(ui, &self.suffix, tokens.font.sm);
        let mut width = prefix_w + suffix_w;
        for ch in &chars {
            width += if ch.is_ascii_digit() {
                digit_w
            } else {
                measure(ui, &ch.to_string(), tokens.font.lg)
            };
        }
        width = width.max(digit_w);
        let (rect, response) = ui.allocate_exact_size(vec2(width, digit_h), Sense::hover());

        let id = response.id.with("flow");
        let digits_now = digit_targets(&chars);
        let mut state = ui
            .data(|d| d.get_temp::<FlowState>(id))
            .unwrap_or(FlowState {
                value: self.value,
                trend: 1,
                digits: digits_now.clone(),
                targets: digits_now.clone(),
            });
        if state.digits.len() != digits_now.len() || state.targets.len() != digits_now.len() {
            state.digits = digits_now.clone();
            state.targets = digits_now.clone();
            state.value = self.value;
        } else if (state.value - self.value).abs() > f64::EPSILON {
            state.trend = if self.value > state.value { 1 } else { -1 };
            state.value = self.value;
            for (i, digit) in digits_now.iter().enumerate() {
                state.targets[i] = roll_target(state.digits[i], *digit, state.trend);
            }
        }

        if ui.is_rect_visible(rect) {
            let mut x = rect.left();
            if !self.prefix.is_empty() {
                ui.painter().text(
                    egui::pos2(x, rect.center().y),
                    Align2::LEFT_CENTER,
                    &self.prefix,
                    FontId::proportional(tokens.font.sm),
                    tokens.color.fg_secondary,
                );
                x += prefix_w;
            }
            let mut digit_i = 0usize;
            for ch in &chars {
                if ch.is_ascii_digit() {
                    let mut target = state.targets[digit_i];
                    let mut shown = if reduced_motion(ui.ctx()) {
                        target
                    } else {
                        spring_f32(ui.ctx(), id.with(digit_i), target, tokens.motion.spring)
                    };
                    // Wrap 9→0 / 0→9 with the committed target so the spring
                    // keeps its velocity and does not start a second turn.
                    if shown >= 10.0 {
                        shown -= 10.0;
                        target -= 10.0;
                        wrap_spring(ui.ctx(), id.with(digit_i), shown);
                    } else if shown < 0.0 {
                        shown += 10.0;
                        target += 10.0;
                        wrap_spring(ui.ctx(), id.with(digit_i), shown);
                    }
                    state.digits[digit_i] = shown;
                    state.targets[digit_i] = target;
                    paint_digit(
                        ui,
                        egui::Rect::from_min_size(
                            egui::pos2(x, rect.top()),
                            vec2(digit_w, digit_h),
                        ),
                        shown,
                        font.clone(),
                        tokens.color.fg,
                    );
                    x += digit_w;
                    digit_i += 1;
                } else {
                    let w = measure(ui, &ch.to_string(), tokens.font.lg);
                    ui.painter().text(
                        egui::pos2(x, rect.center().y),
                        Align2::LEFT_CENTER,
                        ch.to_string(),
                        FontId::proportional(tokens.font.lg),
                        tokens.color.fg,
                    );
                    x += w;
                }
            }
            if !self.suffix.is_empty() {
                ui.painter().text(
                    egui::pos2(x + 4.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &self.suffix,
                    FontId::proportional(tokens.font.sm),
                    tokens.color.fg_secondary,
                );
            }
        }

        ui.data_mut(|d| d.insert_temp(id, state));
        response
    }
}

impl Widget for NumberFlow {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui)
    }
}

fn format_value(value: f64, decimals: usize) -> String {
    if decimals == 0 {
        format!("{}", value.round() as i64)
    } else {
        format!("{:.*}", decimals, value)
    }
}

fn digit_targets(chars: &[char]) -> Vec<f32> {
    chars
        .iter()
        .filter(|c| c.is_ascii_digit())
        .map(|c| c.to_digit(10).unwrap_or(0) as f32)
        .collect()
}

fn roll_target(current: f32, digit: f32, trend: i8) -> f32 {
    let cur = current.rem_euclid(10.0);
    let digit = digit.rem_euclid(10.0);
    // A half-digit band covers spring overshoot and the first frames after a
    // 9→0 wrap, so those cases settle instead of taking another full turn.
    if trend >= 0 {
        if (cur - digit).abs() < 0.5 || cur < digit {
            digit
        } else {
            digit + 10.0
        }
    } else if (cur - digit).abs() < 0.5 || cur > digit {
        digit
    } else {
        digit - 10.0
    }
}

fn wrap_spring(ctx: &egui::Context, spring_id: egui::Id, value: f32) {
    ctx.data_mut(|d| {
        let mut state = d
            .get_temp::<crate::foundation::spring::SpringState>(spring_id)
            .unwrap_or_else(|| crate::foundation::spring::SpringState::at(value));
        state.value = value;
        d.insert_temp(spring_id, state);
    });
}

struct DigitMetrics {
    width: f32,
    height: f32,
}

fn digit_metrics(ui: &Ui, font: &FontId, color: egui::Color32) -> DigitMetrics {
    ui.fonts(|f| {
        let mut width = 0.0_f32;
        let mut ink = 0.0_f32;
        for d in 0..10 {
            let galley = f.layout_no_wrap(d.to_string(), font.clone(), color);
            width = width.max(galley.size().x);
            if galley.mesh_bounds.is_positive() {
                ink = ink.max(galley.mesh_bounds.height());
            }
        }
        DigitMetrics {
            width: width.max(1.0),
            // One point of padding keeps the resting ink inside the clip.
            height: ink.max(font.size * 0.5) + 2.0,
        }
    })
}

fn ink_center_adjust(ui: &Ui, glyph: &str, font: &FontId, color: egui::Color32) -> f32 {
    ui.fonts(|f| {
        let galley = f.layout_no_wrap(glyph.to_owned(), font.clone(), color);
        if galley.mesh_bounds.is_positive() {
            galley.rect.center().y - galley.mesh_bounds.center().y
        } else {
            0.0
        }
    })
}

fn paint_digit(ui: &Ui, rect: egui::Rect, value: f32, font: FontId, color: egui::Color32) {
    // Clip to this cell so a rolling neighbor cannot leave the digit window.
    let clip = rect.intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    let d = value.rem_euclid(10.0);
    let h = rect.height();
    let base = d.floor() as i32;
    for k in (base - 1)..=(base + 2) {
        let y = rect.center().y + (k as f32 - d) * h;
        if y < rect.top() - h || y > rect.bottom() + h {
            continue;
        }
        let glyph = k.rem_euclid(10).to_string();
        // `Painter::text` centers the font line box. Shift so the ink, not the
        // line box, stays centered in the odometer cell.
        let adjust = ink_center_adjust(ui, &glyph, &font, color);
        painter.text(
            egui::pos2(rect.center().x, y + adjust),
            Align2::CENTER_CENTER,
            glyph,
            font.clone(),
            color,
        );
    }
}

fn measure(ui: &Ui, text: &str, size: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    ui.fonts(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            FontId::proportional(size),
            egui::Color32::WHITE,
        )
        .size()
        .x
    })
}

/// Reorder helper used by sortable lists and tests.
pub fn array_move<T>(items: &mut [T], from: usize, to: usize) {
    if from == to || from >= items.len() || to >= items.len() {
        return;
    }
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_move_shifts_neighbors() {
        let mut v = vec![1, 2, 3, 4];
        array_move(&mut v, 0, 2);
        assert_eq!(v, vec![2, 3, 1, 4]);
        array_move(&mut v, 3, 1);
        assert_eq!(v, vec![2, 4, 3, 1]);
        let mut orders = vec!["A", "B", "C", "D"];
        array_move(&mut orders, 0, 2);
        assert_eq!(orders, vec!["B", "C", "A", "D"]);
    }

    #[test]
    fn formats_integers_and_decimals() {
        assert_eq!(format_value(1280.0, 0), "1280");
        assert_eq!(format_value(-3.5, 1), "-3.5");
    }

    #[test]
    fn roll_target_follows_trend_and_ignores_tiny_overshoot() {
        assert!((roll_target(8.0, 1.0, 1) - 11.0).abs() < 1e-5);
        assert!((roll_target(1.0, 8.0, -1) + 2.0).abs() < 1e-5);
        assert!((roll_target(5.0, 7.0, 1) - 7.0).abs() < 1e-5);
        assert!((roll_target(0.3, 0.0, 1) - 0.0).abs() < 1e-5);
        assert!((roll_target(9.7, 9.0, -1) - 9.0).abs() < 1e-5);
    }
}
