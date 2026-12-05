//! The colour arithmetic the state table measures with: a role's sRGB, a
//! translucent role composited over its ground (and a translucent ground
//! over `surface.app`, as core's `measure` does), and the `OKLab` distance.

use systemprompt_theme_decl::{ResolvedColor, Rgba, Role, Scheme};

pub(super) fn role(name: &str) -> Result<Role, String> {
    name.parse().map_err(|e| format!("no role {name}: {e:?}"))
}

pub(super) fn colour(scheme: &Scheme<ResolvedColor>, name: &str) -> Result<Rgba, String> {
    Ok(scheme.get(role(name)?).srgb)
}

pub(super) fn ground(scheme: &Scheme<ResolvedColor>, name: &str) -> Result<Rgba, String> {
    let paint = colour(scheme, name)?;
    if paint.is_opaque() {
        Ok(paint)
    } else {
        Ok(paint.over(colour(scheme, "surface.app")?))
    }
}

pub(super) fn painted(
    scheme: &Scheme<ResolvedColor>,
    name: &str,
    on: &str,
) -> Result<Rgba, String> {
    let paint = colour(scheme, name)?;
    if paint.is_opaque() {
        Ok(paint)
    } else {
        Ok(paint.over(ground(scheme, on)?))
    }
}

pub(super) fn oklab(colour: Rgba) -> [f64; 3] {
    let [red, green, blue] = colour.bytes().map(|byte| {
        let value = f64::from(byte) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    let long = 0.051_445_992_9f64.mul_add(
        blue,
        0.412_221_470_8f64.mul_add(red, 0.536_332_536_3 * green),
    );
    let mid = 0.107_396_956_6f64.mul_add(
        blue,
        0.211_903_498_2f64.mul_add(red, 0.680_699_545_1 * green),
    );
    let short = 0.629_978_700_5f64.mul_add(
        blue,
        0.088_302_461_9f64.mul_add(red, 0.281_718_837_6 * green),
    );
    let [long, mid, short] = [long.cbrt(), mid.cbrt(), short.cbrt()];
    [
        (-0.004_072_046_8f64).mul_add(short, 0.210_454_255_3f64.mul_add(long, 0.793_617_785 * mid)),
        0.450_593_709_9f64.mul_add(
            short,
            1.977_998_495_1f64.mul_add(long, -2.428_592_205 * mid),
        ),
        (-0.808_675_766f64).mul_add(
            short,
            0.025_904_037_1f64.mul_add(long, 0.782_771_766_2 * mid),
        ),
    ]
}

pub(super) fn step(a: Rgba, b: Rgba) -> f64 {
    let (a, b) = (oklab(a), oklab(b));
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>()
        .sqrt()
}
