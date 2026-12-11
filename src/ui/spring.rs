/// Critically / lightly damped spring for smooth Dynamic Island morphing animations.
#[derive(Debug, Clone)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advances the spring simulation by `dt` seconds. Returns `true` if still animating.
    pub fn update(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let force = (self.target - self.value) * self.stiffness;
        let damp = self.velocity * self.damping;
        let accel = force - damp;
        self.velocity += accel * dt;
        self.value += self.velocity * dt;

        if (self.target - self.value).abs() < 0.0015 && self.velocity.abs() < 0.005 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    pub fn is_settled(&self) -> bool {
        (self.target - self.value).abs() < 0.002 && self.velocity.abs() < 0.01
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = Spring::new(0.0, 280.0, 24.0);
        s.set_target(1.0);
        for _ in 0..180 {
            s.update(1.0 / 60.0);
        }
        assert!((s.value - 1.0).abs() < 0.005);
        assert!(s.is_settled());
    }
}
