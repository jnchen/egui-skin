//! Unit cubic-bezier easing, matching CSS `cubic-bezier(x1, y1, x2, y2)`.
//!
//! The curve runs from (0, 0) to (1, 1). Given a linear time `x` in 0..=1,
//! we solve for the curve parameter `t` where X(t) = x, then return Y(t).
//! This is the same timing model used by CSS transitions and by the
//! bezier-easing family of libraries.

/// CSS-style cubic bezier with two control points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// CSS `ease`: cubic-bezier(0.25, 0.1, 0.25, 1).
    pub const fn css_ease() -> Self {
        Self::new(0.25, 0.1, 0.25, 1.0)
    }

    /// CSS `ease-out`: cubic-bezier(0, 0, 0.58, 1).
    pub const fn css_ease_out() -> Self {
        Self::new(0.0, 0.0, 0.58, 1.0)
    }

    /// CSS `ease-in-out`: cubic-bezier(0.42, 0, 0.58, 1).
    pub const fn css_ease_in_out() -> Self {
        Self::new(0.42, 0.0, 0.58, 1.0)
    }

    /// TDesign component curve: cubic-bezier(0.38, 0, 0.24, 1).
    pub const fn tdesign() -> Self {
        Self::new(0.38, 0.0, 0.24, 1.0)
    }

    /// Ant Design ease-in-out: cubic-bezier(0.645, 0.045, 0.355, 1).
    pub const fn ant() -> Self {
        Self::new(0.645, 0.045, 0.355, 1.0)
    }

    /// Arco Design ease-out: cubic-bezier(0.34, 0.69, 0.1, 1).
    pub const fn arco() -> Self {
        Self::new(0.34, 0.69, 0.1, 1.0)
    }

    /// shadcn / Material standard: cubic-bezier(0.4, 0, 0.2, 1).
    pub const fn shadcn() -> Self {
        Self::new(0.4, 0.0, 0.2, 1.0)
    }

    /// Map linear time `x` in 0..=1 onto the eased progress Y.
    pub fn ease(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        // When X and Y share control points, Y(X) is the identity.
        if (self.x1 - self.y1).abs() < f32::EPSILON && (self.x2 - self.y2).abs() < f32::EPSILON {
            return x;
        }
        let t = self.solve_t_for_x(x);
        sample_curve(t, self.y1, self.y2)
    }

    fn solve_t_for_x(self, x: f32) -> f32 {
        let mut t = x;
        for _ in 0..8 {
            let x_est = sample_curve(t, self.x1, self.x2) - x;
            let dx = sample_curve_derivative(t, self.x1, self.x2);
            if dx.abs() < 1e-6 {
                break;
            }
            t = (t - x_est / dx).clamp(0.0, 1.0);
            if x_est.abs() < 1e-6 {
                return t;
            }
        }
        // Bisection fallback when Newton stalls.
        let mut lo = 0.0;
        let mut hi = 1.0;
        t = x;
        for _ in 0..12 {
            let x_est = sample_curve(t, self.x1, self.x2);
            if (x_est - x).abs() < 1e-6 {
                return t;
            }
            if x_est < x {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) * 0.5;
        }
        t
    }
}

fn sample_curve(t: f32, p1: f32, p2: f32) -> f32 {
    // B(t) = 3(1-t)^2 t p1 + 3(1-t) t^2 p2 + t^3
    let u = 1.0 - t;
    3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
}

fn sample_curve_derivative(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * p1 + 6.0 * u * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_are_exact() {
        let c = CubicBezier::css_ease();
        assert_eq!(c.ease(0.0), 0.0);
        assert_eq!(c.ease(1.0), 1.0);
    }

    #[test]
    fn linear_curve_is_identity() {
        let c = CubicBezier::new(0.0, 0.0, 1.0, 1.0);
        // Shared X/Y controls make Y(X) the identity even though t is nonlinear.
        for i in 0..=10 {
            let x = i as f32 / 10.0;
            assert!((c.ease(x) - x).abs() < 1e-4, "x={x}");
        }
    }

    #[test]
    fn ease_out_is_ahead_of_linear_early() {
        let y = CubicBezier::css_ease_out().ease(0.25);
        assert!(y > 0.25, "ease-out should rise faster than linear, got {y}");
    }

    #[test]
    fn clamps_outside_unit_interval() {
        let c = CubicBezier::ant();
        assert_eq!(c.ease(-1.0), 0.0);
        assert_eq!(c.ease(2.0), 1.0);
    }
}
