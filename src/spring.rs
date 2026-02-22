use crate::util::{fast_negexp, LN_2};

/// A critically-damped spring for smooth value interpolation.
///
/// Produces smooth, non-oscillatory transitions with frame-rate independence.
/// The `halflife` parameter controls how fast the value reaches the target:
/// smaller = snappier, larger = smoother.
#[derive(Debug, Clone)]
pub struct DampedSpring {
    value: f32,
    velocity: f32,
}

impl DampedSpring {
    /// Create a new spring at the given initial value with zero velocity.
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
        }
    }

    /// Step the spring toward `target` using the given `halflife` (seconds) and `dt` (seconds).
    ///
    /// Returns the new value.
    pub fn update(&mut self, target: f32, halflife: f32, dt: f32) -> f32 {
        if dt <= 0.0 {
            return self.value;
        }

        // Damping ratio for critical damping
        let d = halflife_to_damping(halflife);
        let decay = fast_negexp(d * dt);

        let error = self.value - target;
        let new_vel = (self.velocity + error * d) * decay - error * d;
        let new_val = (error + (self.velocity + error * d) * dt) * decay + target;

        self.value = new_val;
        self.velocity = new_vel;

        self.value
    }

    /// Current smoothed value.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Current velocity.
    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Hard-set the value (teleport) with zero velocity.
    pub fn set(&mut self, value: f32) {
        self.value = value;
        self.velocity = 0.0;
    }

    /// Hard-set value and velocity.
    pub fn set_with_velocity(&mut self, value: f32, velocity: f32) {
        self.value = value;
        self.velocity = velocity;
    }
}

/// Convert halflife (seconds) to damping coefficient.
fn halflife_to_damping(halflife: f32) -> f32 {
    if halflife <= 0.0 {
        return 1e10; // Essentially instant
    }
    (4.0 * LN_2) / halflife
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spring_converges() {
        let mut s = DampedSpring::new(0.0);
        for _ in 0..100 {
            s.update(1.0, 0.1, 1.0 / 60.0);
        }
        assert!(
            (s.value() - 1.0).abs() < 0.01,
            "Spring should converge to target, got {}",
            s.value()
        );
    }

    #[test]
    fn test_spring_initial_value() {
        let s = DampedSpring::new(5.0);
        assert_eq!(s.value(), 5.0);
        assert_eq!(s.velocity(), 0.0);
    }

    #[test]
    fn test_spring_set() {
        let mut s = DampedSpring::new(0.0);
        s.update(1.0, 0.1, 0.016);
        s.set(10.0);
        assert_eq!(s.value(), 10.0);
        assert_eq!(s.velocity(), 0.0);
    }

    #[test]
    fn test_spring_zero_dt() {
        let mut s = DampedSpring::new(0.0);
        let v = s.update(1.0, 0.1, 0.0);
        assert_eq!(v, 0.0);
    }

    #[test]
    fn test_spring_halflife_affects_speed() {
        let mut fast = DampedSpring::new(0.0);
        let mut slow = DampedSpring::new(0.0);

        for _ in 0..10 {
            fast.update(1.0, 0.05, 1.0 / 60.0);
            slow.update(1.0, 0.5, 1.0 / 60.0);
        }

        // Faster halflife should be closer to target
        assert!(
            (fast.value() - 1.0).abs() < (slow.value() - 1.0).abs(),
            "fast={} slow={}",
            fast.value(),
            slow.value()
        );
    }
}
