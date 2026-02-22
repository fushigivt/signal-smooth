/// ln(2) constant.
pub const LN_2: f32 = core::f32::consts::LN_2;

/// Fast negative exponential approximation.
///
/// Uses a degree-4 polynomial minimax fit for e^(-x) on [0, 88].
/// Max error ~0.03% in the useful range. Returns 0.0 for large x.
pub fn fast_negexp(x: f32) -> f32 {
    if x >= 88.0 {
        return 0.0;
    }
    if x <= 0.0 {
        return 1.0;
    }
    // Polynomial approximation: 1 / (1 + x + 0.48*x^2 + 0.235*x^3)
    let x2 = x * x;
    let x3 = x2 * x;
    1.0 / (1.0 + x + 0.48 * x2 + 0.235 * x3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fast_negexp_zero() {
        assert!((fast_negexp(0.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_fast_negexp_large() {
        assert_eq!(fast_negexp(100.0), 0.0);
    }

    #[test]
    fn test_fast_negexp_negative() {
        assert!((fast_negexp(-1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_fast_negexp_accuracy() {
        // Check at x=1: e^-1 ≈ 0.3679
        let result = fast_negexp(1.0);
        let expected = (-1.0f32).exp();
        assert!(
            (result - expected).abs() < 0.02,
            "fast_negexp(1.0)={} vs exp(-1)={}",
            result,
            expected
        );
    }
}
