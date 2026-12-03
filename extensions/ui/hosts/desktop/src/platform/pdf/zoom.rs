//! The pages drawn around the one in view and the raster size of a page.

// Why: the most device pixels one page is rasterised at. A large page at a
// high scale on a dense display would otherwise ask pdfium for gigabytes of
// RGBA per page, and the pages either side are rendered too.
const PIXEL_BUDGET: f64 = 32.0 * 1024.0 * 1024.0;

pub fn pages_near(visible: &[u32], count: u32, around: u32) -> Vec<u32> {
    let shown: Vec<u32> = visible
        .iter()
        .copied()
        .filter(|page| (1..=count).contains(page))
        .collect();
    let (Some(low), Some(high)) = (shown.iter().min(), shown.iter().max()) else {
        return if count > 0 { vec![1] } else { Vec::new() };
    };
    (low.saturating_sub(around).max(1)..=(high + around).min(count)).collect()
}

// Why: both sides shrink by one factor when the page would pass the pixel
// budget, so the page keeps its shape.
pub fn raster_size(width: f64, height: f64, scale: f64, pixel_ratio: f64) -> (u32, u32) {
    let factor = (scale * pixel_ratio.max(1.0)).max(0.0);
    let (wide, tall) = (width.max(0.0) * factor, height.max(0.0) * factor);
    let area = wide * tall;
    let shrink = if area > PIXEL_BUDGET {
        (PIXEL_BUDGET / area).sqrt()
    } else {
        1.0
    };
    let side = |pixels: f64| (pixels * shrink).ceil().min(f64::from(u16::MAX)) as u32;
    (side(wide), side(tall))
}
