//! Axis ticks at round numbers: a step of one, two or five times a power of
//! ten that covers the data, from zero or below it, in about the number of
//! steps asked for.

/// The ticks of a value axis: from `min` to `max` in steps of `step`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ticks {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Ticks {
    #[must_use]
    pub fn values(&self) -> Vec<f64> {
        let count = ((self.max - self.min) / self.step).round().max(0.0) as usize;
        (0..=count)
            .map(|i| self.step.mul_add(i as f64, self.min))
            .collect()
    }

    // Why: where a value sits on the axis, 0 at `min` and 1 at `max`.
    #[must_use]
    pub fn share(&self, value: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 {
            return 0.0;
        }
        ((value - self.min) / span).clamp(0.0, 1.0)
    }
}

// Why: The ticks for values between `low` and `high` in about `target`
// steps. The axis always holds zero, so a bar starts from it, and a flat
// series still gets an axis one step tall.
#[must_use]
pub fn nice(low: f64, high: f64, target: usize) -> Ticks {
    let (mut low, mut high) = (low.min(0.0), high.max(0.0));
    if !low.is_finite() || !high.is_finite() {
        (low, high) = (0.0, 1.0);
    }
    if (high - low).abs() < f64::EPSILON {
        high = low + 1.0;
    }
    let steps = target.max(2) - 1;
    let range = round_number(high - low, false);
    let step = round_number(range / steps as f64, true);
    Ticks {
        min: (low / step).floor() * step,
        max: (high / step).ceil() * step,
        step,
    }
}

fn round_number(x: f64, round: bool) -> f64 {
    let exponent = x.log10().floor();
    let base = 10f64.powf(exponent);
    let fraction = x / base;
    let nice = if round {
        match fraction {
            f if f < 1.5 => 1.0,
            f if f < 3.0 => 2.0,
            f if f < 7.0 => 5.0,
            _ => 10.0,
        }
    } else {
        match fraction {
            f if f <= 1.0 => 1.0,
            f if f <= 2.0 => 2.0,
            f if f <= 5.0 => 5.0,
            _ => 10.0,
        }
    };
    nice * base
}
