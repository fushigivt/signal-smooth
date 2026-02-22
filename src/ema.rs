use crate::util::{fast_negexp, LN_2};

/// Frame-rate independent exponential moving average.
///
/// Uses a halflife parameter (in seconds) so the smoothing behaves
/// identically regardless of frame rate.
#[derive(Debug, Clone)]
pub struct Ema {
    value: f32,
    initialized: bool,
}

impl Ema {
    /// Create a new EMA. The first sample will be passed through.
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            initialized: true,
        }
    }

    /// Create an uninitialized EMA. The first call to `update` sets the value.
    pub fn uninit() -> Self {
        Self {
            value: 0.0,
            initialized: false,
        }
    }

    /// Feed a new sample. `halflife` is in seconds, `dt` is frame delta in seconds.
    pub fn update(&mut self, target: f32, halflife: f32, dt: f32) -> f32 {
        if !self.initialized {
            self.value = target;
            self.initialized = true;
            return self.value;
        }

        if dt <= 0.0 || halflife <= 0.0 {
            self.value = target;
            return self.value;
        }

        let alpha = 1.0 - fast_negexp((LN_2 * dt) / halflife);
        self.value += alpha * (target - self.value);
        self.value
    }

    /// Current smoothed value.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Hard-set the value.
    pub fn set(&mut self, value: f32) {
        self.value = value;
        self.initialized = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ema_converges() {
        let mut ema = Ema::new(0.0);
        for _ in 0..200 {
            ema.update(1.0, 0.05, 1.0 / 60.0);
        }
        assert!(
            (ema.value() - 1.0).abs() < 0.01,
            "EMA should converge, got {}",
            ema.value()
        );
    }

    #[test]
    fn test_ema_uninit_passthrough() {
        let mut ema = Ema::uninit();
        let v = ema.update(5.0, 0.1, 0.016);
        assert!((v - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_ema_set() {
        let mut ema = Ema::new(0.0);
        ema.set(10.0);
        assert_eq!(ema.value(), 10.0);
    }

    #[test]
    fn test_ema_frame_rate_independence() {
        // Run at 60fps for 1 second
        let mut ema60 = Ema::new(0.0);
        for _ in 0..60 {
            ema60.update(1.0, 0.1, 1.0 / 60.0);
        }

        // Run at 30fps for 1 second
        let mut ema30 = Ema::new(0.0);
        for _ in 0..30 {
            ema30.update(1.0, 0.1, 1.0 / 30.0);
        }

        // Should be approximately the same
        assert!(
            (ema60.value() - ema30.value()).abs() < 0.05,
            "60fps={} 30fps={}",
            ema60.value(),
            ema30.value()
        );
    }
}
