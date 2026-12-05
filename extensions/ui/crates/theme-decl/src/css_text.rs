//! How resolved values are written as CSS text.
//!
//! Numbers keep at most four decimals with trailing zeros dropped. Colours
//! are written as `oklch()`, the form every value is authored in, so the
//! generated files read like the site's own; the browser maps them into
//! gamut itself. Zero lengths are written bare, as the site writes them.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use crate::color::Rgba;
use crate::css_target::ChannelForm;
use crate::decl_motion::Easing;
use crate::decl_scale::{Corners, FontSize};
use crate::resolve::{ResolvedColor, ResolvedGradient, ResolvedShadow};

const ROOT_PX: f64 = 16.0;

#[must_use]
pub(crate) fn num(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    format!("{}", rounded + 0.0)
}

fn rounded1(value: f64) -> String {
    format!("{}", (value * 10.0).round() / 10.0 + 0.0)
}

pub(crate) fn px(value: f64) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else {
        format!("{}px", num(value))
    }
}

pub(crate) fn ms(value: f64) -> String {
    format!("{}ms", num(value))
}

pub(crate) fn em(value: f64) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else {
        format!("{}em", num(value))
    }
}

fn rem(px_value: f64) -> String {
    format!("{}rem", num(px_value / ROOT_PX))
}

pub(crate) fn color(value: ResolvedColor) -> String {
    let oklch = value.oklch;
    let body = format!(
        "{} {} {}",
        num(oklch.lightness()),
        num(oklch.chroma()),
        num(oklch.hue())
    );
    if value.srgb.is_opaque() {
        format!("oklch({body})")
    } else {
        format!("oklch({body} / {})", num(value.srgb.alpha))
    }
}

pub(crate) fn corners(value: &Corners) -> String {
    let [a, b, c, d] = value.0;
    if [b, c, d]
        .iter()
        .all(|other| (*other - a).abs() < f64::EPSILON)
    {
        px(a)
    } else {
        [a, b, c, d].map(px).join(" ")
    }
}

pub(crate) fn shadows(layers: &[ResolvedShadow]) -> String {
    if layers.is_empty() {
        return "none".to_owned();
    }
    let layer = |shadow: &ResolvedShadow| {
        let mut parts = Vec::with_capacity(6);
        if shadow.inset {
            parts.push("inset".to_owned());
        }
        parts.extend([px(shadow.x), px(shadow.y), px(shadow.blur)]);
        if shadow.spread != 0.0 {
            parts.push(px(shadow.spread));
        }
        parts.push(color(ResolvedColor {
            oklch: shadow.oklch,
            srgb: shadow.color,
        }));
        parts.join(" ")
    };
    layers.iter().map(layer).collect::<Vec<_>>().join(", ")
}

pub(crate) fn gradient(value: &ResolvedGradient) -> String {
    let mut parts = vec![format!("{}deg", num(value.angle))];
    for (stop, at) in &value.stops {
        parts.push(at.map_or_else(
            || color(*stop),
            |position| format!("{} {}%", color(*stop), num(position)),
        ));
    }
    format!("linear-gradient({})", parts.join(", "))
}

pub(crate) fn channels(value: Rgba, form: ChannelForm) -> String {
    let [r, g, b] = value.bytes();
    if form == ChannelForm::Rgb {
        return format!("{r}, {g}, {b}");
    }
    let [r, g, b] = [r, g, b].map(|byte| f64::from(byte) / 255.0);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let spread = high - low;
    let lightness = f64::midpoint(high, low);
    let (hue, saturation) = if spread == 0.0 {
        (0.0, 0.0)
    } else {
        let hue = if (high - r).abs() < f64::EPSILON {
            ((g - b) / spread).rem_euclid(6.0)
        } else if (high - g).abs() < f64::EPSILON {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        };
        let saturation = spread / (1.0 - 2.0f64.mul_add(lightness, -1.0).abs());
        (hue * 60.0, saturation)
    };
    match form {
        ChannelForm::Hue => rounded1(hue),
        _ => format!(
            "{}, {}%, {}%",
            rounded1(hue),
            rounded1(saturation * 100.0),
            rounded1(lightness * 100.0)
        ),
    }
}

pub(crate) fn families(stack: &[String]) -> String {
    stack
        .iter()
        .map(|family| {
            if family.contains(' ') {
                format!("\"{family}\"")
            } else {
                family.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn font_size(size: &FontSize) -> String {
    match size {
        FontSize::Fixed(value) => px(*value),
        FontSize::Fluid(fluid) => format!(
            "clamp({}, {}rem + {}vw, {})",
            rem(fluid.min),
            num(fluid.rem),
            num(fluid.vw),
            rem(fluid.max)
        ),
    }
}

pub(crate) fn easing(value: Easing) -> String {
    match value {
        Easing::Keyword(keyword) => keyword.css().to_owned(),
        Easing::CubicBezier(curve) => {
            format!("cubic-bezier({})", curve.cubic_bezier.map(num).join(", "))
        },
    }
}
