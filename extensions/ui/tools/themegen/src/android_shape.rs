//! The shape and spacing resources in dp: the radius scale, each corner set
//! as four per-corner radii, the space scale and the control metrics.

use systemprompt_theme::{Corners, RadiusStep, ResolvedTheme, SpaceStep};

use crate::android_res::{CLOSE, OPEN, dimen, num, snake, xml_header};
use crate::web::Stamp;

// Why: Compose's corner shapes take start and end, not left and right, so a
// notched corner follows the layout direction; the theme's order is
// [top-left, top-right, bottom-right, bottom-left].
const CORNERS: [&str; 4] = ["top_start", "top_end", "bottom_end", "bottom_start"];

fn dp(value: f64) -> String {
    format!("{}dp", num(value))
}

#[expect(clippy::float_cmp, reason = "exact equality is what the test asserts")]
fn radius(out: &mut String, name: &str, corners: &Corners) {
    let [first, ..] = corners.0;
    if corners.0.iter().all(|r| *r == first) {
        dimen(out, name, dp(first));
    } else {
        for (corner, value) in CORNERS.iter().zip(corners.0) {
            dimen(out, &format!("{name}_{corner}"), dp(value));
        }
    }
}

pub(crate) fn shape_xml(theme: &ResolvedTheme, stamp: &Stamp) -> String {
    let mut out = xml_header(stamp);
    out.push_str(OPEN);
    for step in RadiusStep::ALL {
        radius(&mut out, &format!("radius_{step}"), theme.radius.get(*step));
    }
    for (name, corners) in &theme.radius_extra {
        radius(
            &mut out,
            &format!("radius_{}", snake(name.as_str())),
            corners,
        );
    }
    for (name, corners) in &theme.corners {
        for (corner, value) in CORNERS.iter().zip(corners.0) {
            dimen(
                &mut out,
                &format!("corners_{}_{corner}", snake(name.as_str())),
                dp(value),
            );
        }
    }
    out.push_str(CLOSE);
    out
}

pub(crate) fn space_xml(theme: &ResolvedTheme, stamp: &Stamp) -> String {
    let mut out = xml_header(stamp);
    out.push_str(OPEN);
    for step in SpaceStep::ALL {
        dimen(
            &mut out,
            &format!("space_{step}"),
            dp(*theme.space.get(*step)),
        );
    }
    for (name, value) in &theme.space_extra {
        dimen(
            &mut out,
            &format!("space_{}", snake(name.as_str())),
            dp(*value),
        );
    }
    let metrics = &theme.metrics;
    for (step, value) in [
        ("sm", metrics.control.sm),
        ("md", metrics.control.md),
        ("lg", metrics.control.lg),
    ] {
        dimen(&mut out, &format!("control_{step}"), dp(value));
    }
    dimen(&mut out, "row", dp(metrics.row));
    dimen(&mut out, "row_tall", dp(metrics.row_tall));
    dimen(&mut out, "min_hit_target", dp(metrics.min_hit_target));
    out.push_str(CLOSE);
    out
}
