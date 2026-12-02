//! Zoom steps, fit-width, the pages in view and the raster size of a page.

pub const ZOOM_LEVELS: [f64; 7] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0];

const MIN: f64 = ZOOM_LEVELS[0];
const MAX: f64 = ZOOM_LEVELS[ZOOM_LEVELS.len() - 1];
const NEAR: f64 = 0.01;

/// A zoom: a scale, or the widest page's width in the room there is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zoom {
    Scale(f64),
    Fit,
}

pub fn zoom_in(scale: f64) -> f64 {
    ZOOM_LEVELS
        .iter()
        .copied()
        .find(|level| *level > scale + NEAR)
        .unwrap_or(MAX)
}

pub fn zoom_out(scale: f64) -> f64 {
    ZOOM_LEVELS
        .iter()
        .rev()
        .copied()
        .find(|level| *level < scale - NEAR)
        .unwrap_or(MIN)
}

pub fn fit_width(width: f64, room: f64) -> f64 {
    if width <= 0.0 || room <= 0.0 {
        return 1.0;
    }
    (room / width).clamp(MIN, MAX)
}

pub fn scale_of(zoom: Zoom, width: f64, room: f64) -> f64 {
    match zoom {
        Zoom::Fit => fit_width(width, room),
        Zoom::Scale(scale) => scale,
    }
}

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

pub fn clamp_page(page: f64, count: u32) -> u32 {
    let page = if page.is_nan() { 1.0 } else { page.round() };
    page.clamp(1.0, f64::from(count.max(1))) as u32
}

pub fn raster_size(width: f64, height: f64, scale: f64, pixel_ratio: f64) -> (u32, u32) {
    let factor = (scale * pixel_ratio.max(1.0)).max(0.0);
    let side = |points: f64| (points.max(0.0) * factor).ceil().min(f64::from(u16::MAX)) as u32;
    (side(width), side(height))
}
