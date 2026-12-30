//! Damped harmonic spring, the same physical model used by Motion-style
//! layout and gesture animation: stiffness pulls toward the target, damping
//! removes energy, mass sets inertia. Under-damped springs overshoot.

/// Spring coefficients. Themes can retune these without changing widgets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Spring {
    pub const fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    /// Critically-ish damped UI spring: settles quickly with little bounce.
    pub const fn ui() -> Self {
        Self::new(420.0, 34.0, 1.0)
    }

    /// Slightly under-damped: a small overshoot, used by switches.
    pub const fn snappy() -> Self {
        Self::new(520.0, 22.0, 1.0)
    }

    /// Softer spring for layout slides.
    pub const fn gentle() -> Self {
        Self::new(280.0, 28.0, 1.0)
    }
}

/// Position + velocity of one scalar spring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringState {
    pub value: f32,
    pub velocity: f32,
}

impl SpringState {
    pub fn at(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    /// Advance toward `target` by `dt` seconds. Returns true while still moving.
    pub fn step(&mut self, target: f32, dt: f32, spring: Spring) -> bool {
        let dt = dt.clamp(0.0, 1.0 / 30.0);
        if dt <= 0.0 {
            return (self.value - target).abs() > 0.01 || self.velocity.abs() > 0.01;
        }
        // Two substeps keep the integrator stable at 60 Hz.
        let h = dt * 0.5;
        for _ in 0..2 {
            let mass = spring.mass.max(0.001);
            let force = -spring.stiffness * (self.value - target) - spring.damping * self.velocity;
            self.velocity += (force / mass) * h;
            self.value += self.velocity * h;
        }
        let moving = (self.value - target).abs() > 0.05 || self.velocity.abs() > 0.05;
        if !moving {
            self.value = target;
            self.velocity = 0.0;
        }
        moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles_on_target() {
        let mut s = SpringState::at(0.0);
        let spring = Spring::ui();
        for _ in 0..180 {
            s.step(100.0, 1.0 / 60.0, spring);
        }
        assert!((s.value - 100.0).abs() < 0.2, "settled at {}", s.value);
        assert!(s.velocity.abs() < 0.2);
    }

    #[test]
    fn snappy_spring_overshoots() {
        let mut s = SpringState::at(0.0);
        let spring = Spring::snappy();
        let mut peak = 0.0_f32;
        for _ in 0..40 {
            s.step(1.0, 1.0 / 60.0, spring);
            peak = peak.max(s.value);
        }
        assert!(peak > 1.02, "expected overshoot, peak={peak}");
    }
}
