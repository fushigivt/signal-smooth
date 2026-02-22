/// 1-Euro filter for adaptive low-pass smoothing.
///
/// Smooths slow movements aggressively (low cutoff) while passing through
/// fast movements with minimal lag (high cutoff). Ideal for face tracking
/// where jitter during stillness is undesirable but fast motions must track.
///
/// Reference: Casiez et al., "1-Euro Filter: A Simple Speed-based Low-pass Filter
/// for Noisy Input in Interactive Systems", CHI 2012.
#[derive(Debug, Clone)]
pub struct OneEuroFilter {
    /// Minimum cutoff frequency (Hz) — lower = smoother at rest
    min_cutoff: f32,
    /// Speed coefficient — higher = less smoothing during fast motion
    beta: f32,
    /// Cutoff for derivative computation
    d_cutoff: f32,
    /// Previous filtered value
    x_prev: Option<f32>,
    /// Previous filtered derivative
    dx_prev: f32,
}

impl OneEuroFilter {
    /// Create a new filter with the given min cutoff (Hz) and beta.
    pub fn new(min_cutoff: f32, beta: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff: 1.0,
            x_prev: None,
            dx_prev: 0.0,
        }
    }

    /// Create with explicit derivative cutoff.
    pub fn with_d_cutoff(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff,
            x_prev: None,
            dx_prev: 0.0,
        }
    }

    /// Filter a new sample. `dt` is the time since the last sample in seconds.
    pub fn filter(&mut self, x: f32, dt: f32) -> f32 {
        let dt = if dt <= 0.0 { 1.0 / 60.0 } else { dt };

        match self.x_prev {
            None => {
                self.x_prev = Some(x);
                self.dx_prev = 0.0;
                x
            }
            Some(prev) => {
                // Estimate derivative
                let dx = (x - prev) / dt;

                // Smooth the derivative
                let alpha_d = smoothing_factor(dt, self.d_cutoff);
                let dx_hat = exponential_smoothing(alpha_d, dx, self.dx_prev);
                self.dx_prev = dx_hat;

                // Adaptive cutoff
                let cutoff = self.min_cutoff + self.beta * dx_hat.abs();

                // Smooth the signal
                let alpha = smoothing_factor(dt, cutoff);
                let x_hat = exponential_smoothing(alpha, x, prev);
                self.x_prev = Some(x_hat);

                x_hat
            }
        }
    }

    /// Current filtered value, or 0.0 if no samples yet.
    pub fn value(&self) -> f32 {
        self.x_prev.unwrap_or(0.0)
    }

    /// Reset the filter state.
    pub fn reset(&mut self) {
        self.x_prev = None;
        self.dx_prev = 0.0;
    }
}

/// Compute the smoothing factor alpha from dt and cutoff frequency.
fn smoothing_factor(dt: f32, cutoff: f32) -> f32 {
    let tau = 1.0 / (2.0 * core::f32::consts::PI * cutoff);
    dt / (dt + tau)
}

/// One step of exponential smoothing.
fn exponential_smoothing(alpha: f32, x: f32, x_prev: f32) -> f32 {
    alpha * x + (1.0 - alpha) * x_prev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_sample_passthrough() {
        let mut f = OneEuroFilter::new(1.0, 0.0);
        let v = f.filter(5.0, 0.016);
        assert!((v - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_smooths_jitter() {
        let mut f = OneEuroFilter::new(1.0, 0.0);
        // Feed alternating values simulating jitter
        f.filter(0.0, 0.016);
        for _ in 0..20 {
            f.filter(0.1, 0.016);
            f.filter(-0.1, 0.016);
        }
        // Output should be close to 0 (smoothed jitter)
        assert!(
            f.value().abs() < 0.1,
            "Jitter should be smoothed, got {}",
            f.value()
        );
    }

    #[test]
    fn test_tracks_fast_motion() {
        let mut f = OneEuroFilter::new(1.0, 10.0);
        f.filter(0.0, 0.016);
        // Large step
        f.filter(10.0, 0.016);
        f.filter(10.0, 0.016);
        f.filter(10.0, 0.016);
        // With high beta, should track relatively quickly
        assert!(
            f.value() > 5.0,
            "Should track fast motion, got {}",
            f.value()
        );
    }

    #[test]
    fn test_reset() {
        let mut f = OneEuroFilter::new(1.0, 0.5);
        f.filter(5.0, 0.016);
        f.filter(10.0, 0.016);
        f.reset();
        assert_eq!(f.value(), 0.0);
        let v = f.filter(3.0, 0.016);
        assert!((v - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_zero_dt_uses_default() {
        let mut f = OneEuroFilter::new(1.0, 0.5);
        f.filter(1.0, 0.0);
        let v = f.filter(2.0, 0.0);
        // Should not panic or produce NaN
        assert!(v.is_finite());
    }
}
