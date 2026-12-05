//! Samples a spring's unit step response for a CSS `linear()` easing.
//!
//! A spring of perceptual duration `d` and bounce `b` has mass 1, angular
//! frequency `w = 2pi / d` and damping ratio `z = 1 - b` for `b >= 0` or
//! `1 / (1 + b)` below. The step from 0 to 1 at rest is solved in closed
//! form for the under, critically and over damped cases. It is sampled at 60
//! points per second until it settles, which is when position stays within
//! 0.002 of the target and speed within 0.02 per second (found by bisection
//! on the response envelope, capped at 120 s), with between 2 and 240
//! intervals. These are the sample points the toolkit's own spring uses for
//! the same easing.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::f64::consts::TAU;

const POSITION_EPS: f64 = 0.002;
const VELOCITY_EPS: f64 = 0.02;
const MAX_SETTLE: f64 = 120.0;
const SAMPLES_PER_SECOND: f64 = 60.0;
const MAX_INTERVALS: u32 = 240;
const CRITICAL_BAND: f64 = 1e-4;
const BISECT_ROUNDS: usize = 40;

/// A spring that cannot be sampled.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum SpringError {
    #[error("spring duration {0} is not a positive number of seconds")]
    Duration(f64),
    #[error("spring bounce {0} is outside (-1, 1)")]
    Bounce(f64),
}

/// The samples of a `linear()` easing, first 0 and last 1, and its duration.
#[derive(Debug, Clone, PartialEq)]
pub struct SpringEasing {
    pub samples: Vec<f64>,
    pub duration_ms: u32,
}

impl SpringEasing {
    #[must_use]
    pub fn css(&self) -> String {
        let mut out = String::from("linear(");
        for (index, sample) in self.samples.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            let rounded = (sample * 1000.0).round() / 1000.0;
            out.push_str(&(rounded + 0.0).to_string());
        }
        out.push(')');
        out
    }
}

#[derive(Debug, Clone, Copy)]
enum Response {
    Under {
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        sigma: f64,
        wd: f64,
    },
    Critical {
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        omega: f64,
    },
    Over {
        c1: f64,
        c2: f64,
        r1: f64,
        r2: f64,
    },
}

impl Response {
    fn step(duration: f64, bounce: f64) -> Self {
        let omega = TAU / duration;
        let zeta = if bounce >= 0.0 {
            1.0 - bounce
        } else {
            1.0 / (1.0 + bounce)
        };
        let a = -1.0;
        if (zeta - 1.0).abs() < CRITICAL_BAND {
            let b = omega * a;
            Self::Critical {
                a,
                b,
                c: omega.mul_add(-a, b),
                d: -omega * b,
                omega,
            }
        } else if zeta < 1.0 {
            let sigma = zeta * omega;
            let wd = omega * zeta.mul_add(-zeta, 1.0).sqrt();
            let b = sigma * a / wd;
            Self::Under {
                a,
                b,
                c: sigma.mul_add(-a, b * wd),
                d: sigma.mul_add(-b, -a * wd),
                sigma,
                wd,
            }
        } else {
            let root = zeta.mul_add(zeta, -1.0).sqrt();
            let r1 = -omega * (zeta - root);
            let r2 = -omega * (zeta + root);
            let c1 = -r2 * a / (r1 - r2);
            Self::Over {
                c1,
                c2: a - c1,
                r1,
                r2,
            }
        }
    }

    fn offset(self, t: f64) -> f64 {
        match self {
            Self::Under {
                a, b, sigma, wd, ..
            } => (-sigma * t).exp() * b.mul_add((wd * t).sin(), a * (wd * t).cos()),
            Self::Critical { a, b, omega, .. } => b.mul_add(t, a) * (-omega * t).exp(),
            Self::Over { c1, c2, r1, r2 } => c2.mul_add((r2 * t).exp(), c1 * (r1 * t).exp()),
        }
    }

    fn settle(self) -> f64 {
        let t = match self {
            Self::Under {
                a, b, c, d, sigma, ..
            } => {
                let tp = (a.hypot(b) / POSITION_EPS).ln();
                let tv = (c.hypot(d) / VELOCITY_EPS).ln();
                tp.max(tv) / sigma
            },
            Self::Critical { a, b, c, d, omega } => {
                let tail = |p: f64, q: f64, t: f64| {
                    let at = |t: f64| (q.mul_add(t, p) * (-omega * t).exp()).abs();
                    let peak = if q == 0.0 { -1.0 } else { 1.0 / omega - p / q };
                    at(t).max(if peak > t { at(peak) } else { 0.0 })
                };
                bisect(
                    |t| tail(a, b, t) <= POSITION_EPS && tail(c, d, t) <= VELOCITY_EPS,
                    1.0 / omega,
                )
            },
            Self::Over { c1, c2, r1, r2 } => {
                let position = |t: f64| c2.abs().mul_add((r2 * t).exp(), c1.abs() * (r1 * t).exp());
                let speed = |t: f64| {
                    (c2 * r2)
                        .abs()
                        .mul_add((r2 * t).exp(), (c1 * r1).abs() * (r1 * t).exp())
                };
                bisect(
                    |t| position(t) <= POSITION_EPS && speed(t) <= VELOCITY_EPS,
                    -1.0 / r1,
                )
            },
        };
        if t.is_finite() {
            t.clamp(0.0, MAX_SETTLE)
        } else {
            MAX_SETTLE
        }
    }
}

fn bisect(ok: impl Fn(f64) -> bool, scale: f64) -> f64 {
    if ok(0.0) {
        return 0.0;
    }
    let mut high = scale.max(1e-3);
    while !ok(high) {
        high *= 2.0;
        if high > MAX_SETTLE {
            return MAX_SETTLE;
        }
    }
    let mut low = 0.0;
    for _ in 0..BISECT_ROUNDS {
        let middle = f64::midpoint(low, high);
        if ok(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

fn intervals(total: f64) -> u32 {
    let wanted = (total * SAMPLES_PER_SECOND).ceil();
    (2..=MAX_INTERVALS)
        .find(|count| f64::from(*count) >= wanted)
        .unwrap_or(MAX_INTERVALS)
}

fn millis(total: f64) -> u32 {
    let wanted = (total * 1000.0).round();
    (0..=u32::MAX)
        .find(|ms| f64::from(*ms) >= wanted)
        .unwrap_or(u32::MAX)
}

pub fn spring_css_linear(duration: f64, bounce: f64) -> Result<SpringEasing, SpringError> {
    if !(duration.is_finite() && duration > 0.0 && duration < 1e4) {
        return Err(SpringError::Duration(duration));
    }
    if !(bounce.is_finite() && bounce > -1.0 && bounce < 1.0) {
        return Err(SpringError::Bounce(bounce));
    }
    let response = Response::step(duration, bounce);
    let settle = response.settle();
    let total = settle.max(1.0 / SAMPLES_PER_SECOND);
    let count = intervals(total);
    let mut samples = Vec::with_capacity(usize::try_from(count).unwrap_or(0) + 1);
    samples.push(0.0);
    for index in 1..count {
        let t = total * f64::from(index) / f64::from(count);
        samples.push(1.0 + response.offset(t));
    }
    samples.push(1.0);
    Ok(SpringEasing {
        samples,
        duration_ms: millis(total),
    })
}
