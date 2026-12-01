#[derive(Debug, Clone, Copy, Default)]
pub struct WindStatistics {
    pub mean_speed: Option<f64>,
    pub mean_power_density: Option<f64>,
    pub valid_samples: usize,
    pub missing_samples: usize,
}

pub fn mean(values: &[f64]) -> Option<f64> {
    let mut sum = 0.0;
    let mut count = 0usize;
    for value in values.iter().copied().filter(|v| v.is_finite()) {
        sum += value;
        count += 1;
    }
    (count > 0).then_some(sum / count as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_non_finite_values() {
        assert_eq!(mean(&[1.0, 3.0, f64::NAN]), Some(2.0));
        assert_eq!(mean(&[f64::NAN]), None);
    }
}
