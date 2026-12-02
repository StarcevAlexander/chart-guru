/// Computes "nice" axis ticks covering `[min, max]`: a rounded step and
/// tick values always including both ends.
pub fn nice_ticks(min: f64, max: f64, target_count: usize) -> Vec<f64> {
    if max <= min {
        return vec![min];
    }
    let span = max - min;
    let raw_step = span / target_count.max(1) as f64;
    let magnitude = 10f64.powf(raw_step.abs().log10().floor());
    let normalized = raw_step / magnitude;
    let candidates = [1.0, 2.0, 5.0, 10.0];
    let best = candidates
        .iter()
        .copied()
        .min_by(|a, b| {
            (normalized / a)
                .abs()
                .ln()
                .abs()
                .partial_cmp(&(normalized / b).abs().ln().abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(10.0);
    let step = best * magnitude;
    let mut ticks = Vec::new();
    let mut value = (min / step).ceil() * step;
    while value <= max + f64::EPSILON {
        ticks.push(quantize(value));
        value += step;
    }
    if ticks.first().copied().unwrap_or(min) > min {
        ticks.insert(0, min);
    }
    if ticks.last().copied().unwrap_or(max) < max {
        ticks.push(max);
    }
    ticks
}

fn quantize(value: f64) -> f64 {
    (value * 1e9).round() / 1e9
}

/// The linear scale mapping data values into pixel space.
#[derive(Debug, Clone)]
pub struct LinearScale {
    domain_min: f64,
    domain_max: f64,
    range_min: f64,
    range_max: f64,
}

impl LinearScale {
    /// Builds a scale from a data domain into a pixel range.
    pub fn new(domain_min: f64, domain_max: f64, range_min: f64, range_max: f64) -> Self {
        LinearScale {
            domain_min,
            domain_max,
            range_min,
            range_max,
        }
    }

    /// Maps one data value into the pixel range (clamped to both ends).
    pub fn apply(&self, value: f64) -> f64 {
        let fraction = (value - self.domain_min) / (self.domain_max - self.domain_min);
        self.range_min + fraction.clamp(0.0, 1.0) * (self.range_max - self.range_min)
    }

    /// The domain maximum, ignoring a requested zero baseline.
    pub fn domain_max(&self) -> f64 {
        self.domain_max
    }

    /// The domain minimum.
    pub fn domain_min(&self) -> f64 {
        self.domain_min
    }
}

/// Builds a bar-value domain: zero-based when values are non-negative,
/// symmetric otherwise.
pub fn bar_domain(values: &[f64]) -> (f64, f64) {
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if min >= 0.0 {
        (0.0, max)
    } else if max <= 0.0 {
        (min, 0.0)
    } else {
        let bound = min.abs().max(max);
        (-bound, bound)
    }
}

/// A category axis: evenly spaced slots for labels.
#[derive(Debug, Clone)]
pub struct CategoryAxis {
    labels: Vec<String>,
    range_min: f64,
    range_max: f64,
}

impl CategoryAxis {
    /// Builds a category axis over a pixel range.
    pub fn new(labels: &[&str], range_min: f64, range_max: f64) -> Self {
        CategoryAxis {
            labels: labels.iter().map(|s| (*s).to_string()).collect(),
            range_min,
            range_max,
        }
    }

    /// The band center of slot `index`.
    pub fn center(&self, index: usize) -> f64 {
        let bands = self.labels.len().max(1) as f64;
        let width = (self.range_max - self.range_min) / bands;
        self.range_min + width * (index as f64 + 0.5)
    }

    /// The band width.
    pub fn band_width(&self) -> f64 {
        (self.range_max - self.range_min) / self.labels.len().max(1) as f64
    }

    /// The label of slot `index`.
    pub fn label(&self, index: usize) -> &str {
        &self.labels[index]
    }

    /// How many slots the axis has.
    pub fn len(&self) -> usize {
        self.labels.len()
    }

    /// Whether the axis has no slots.
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_ticks_cover_both_ends() {
        let ticks = nice_ticks(0.0, 10.0, 5);
        assert_eq!(ticks.first(), Some(&0.0));
        assert_eq!(ticks.last(), Some(&10.0));
        let step = ticks[1] - ticks[0];
        assert!((step - 2.0).abs() < 1e-9);
    }

    #[test]
    fn nice_ticks_round_step_to_pretty_values() {
        let ticks = nice_ticks(0.0, 100.0, 7);
        let step = ticks[1] - ticks[0];
        assert!((step - 20.0).abs() < 1e-9, "step {step} not pretty");
    }

    #[test]
    fn degenerate_domain_is_single_tick() {
        assert_eq!(nice_ticks(5.0, 5.0, 5), vec![5.0]);
    }

    #[test]
    fn scale_maps_and_clamps() {
        let scale = LinearScale::new(0.0, 100.0, 0.0, 200.0);
        assert_eq!(scale.apply(0.0), 0.0);
        assert_eq!(scale.apply(50.0), 100.0);
        assert_eq!(scale.apply(100.0), 200.0);
        assert_eq!(scale.apply(150.0), 200.0);
        assert_eq!(scale.apply(-10.0), 0.0);
    }

    #[test]
    fn bar_domain_zero_based_for_positive() {
        assert_eq!(bar_domain(&[3.0, 7.0, 1.0]), (0.0, 7.0));
        assert_eq!(bar_domain(&[-4.0, -1.0]), (-4.0, 0.0));
        assert_eq!(bar_domain(&[-5.0, 3.0]), (-5.0, 5.0));
    }

    #[test]
    fn category_axis_bands() {
        let axis = CategoryAxis::new(&["mon", "tue", "wed", "thu"], 0.0, 400.0);
        assert_eq!(axis.band_width(), 100.0);
        assert_eq!(axis.center(0), 50.0);
        assert_eq!(axis.center(3), 350.0);
        assert_eq!(axis.label(1), "tue");
        assert_eq!(axis.len(), 4);
    }
}
