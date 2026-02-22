/// Apply a smoothstep deadzone to a value.
///
/// Values below `deadzone` are smoothly faded to zero using a cubic smoothstep.
/// Values above `deadzone` ramp from 0 to their full magnitude.
/// This prevents jitter at rest while preserving full range of motion.
pub fn apply_deadzone(value: f32, deadzone: f32) -> f32 {
    if deadzone <= 0.0 {
        return value;
    }

    let abs_val = value.abs();
    if abs_val < deadzone {
        // Smoothstep fade within deadzone
        let t = abs_val / deadzone;
        let smoothed = t * t * (3.0 - 2.0 * t);
        smoothed * value.signum() * deadzone
    } else {
        value
    }
}

/// Apply deadzone symmetrically: remap so that the output starts at 0
/// just outside the deadzone and reaches the original magnitude at full range.
pub fn apply_deadzone_symmetric(value: f32, deadzone: f32) -> f32 {
    if deadzone <= 0.0 {
        return value;
    }

    let abs_val = value.abs();
    if abs_val <= deadzone {
        0.0
    } else {
        // Remap [deadzone, 1.0] → [0.0, 1.0]
        let sign = value.signum();
        let remapped = (abs_val - deadzone) / (1.0 - deadzone).max(1e-6);
        remapped * sign
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deadzone_zero_passes_through() {
        assert!((apply_deadzone(0.5, 0.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_deadzone_below_threshold() {
        let v = apply_deadzone(0.01, 0.1);
        assert!(v.abs() < 0.01, "Small value should be nearly zero, got {}", v);
    }

    #[test]
    fn test_deadzone_above_threshold() {
        let v = apply_deadzone(0.5, 0.1);
        assert!((v - 0.5).abs() < 1e-6, "Value above deadzone should pass through, got {}", v);
    }

    #[test]
    fn test_deadzone_negative() {
        let v = apply_deadzone(-0.01, 0.1);
        assert!(v.abs() < 0.01, "Small negative should be nearly zero, got {}", v);
    }

    #[test]
    fn test_symmetric_deadzone_in_zone() {
        assert_eq!(apply_deadzone_symmetric(0.05, 0.1), 0.0);
    }

    #[test]
    fn test_symmetric_deadzone_outside() {
        let v = apply_deadzone_symmetric(0.55, 0.1);
        assert!(v > 0.0 && v < 0.55, "Should remap, got {}", v);
    }

    #[test]
    fn test_symmetric_deadzone_negative() {
        let v = apply_deadzone_symmetric(-0.55, 0.1);
        assert!(v < 0.0, "Should be negative, got {}", v);
    }
}
