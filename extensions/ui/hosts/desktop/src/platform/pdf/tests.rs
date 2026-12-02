//! Ports of dynwork `test/views/drive/pdf.test.ts` (the arithmetic cases).

use super::zoom::{
    ZOOM_LEVELS, Zoom, clamp_page, fit_width, pages_near, raster_size, scale_of, zoom_in, zoom_out,
};

#[test]
fn the_buttons_step_through_the_levels_and_stop_at_both_ends() {
    assert_eq!(zoom_in(1.0), 1.25);
    assert_eq!(zoom_out(1.0), 0.75);
    assert_eq!(zoom_in(3.0), 3.0);
    assert_eq!(zoom_out(0.5), 0.5);
    let mut seen = vec![0.5];
    for _ in ZOOM_LEVELS {
        seen.push(zoom_in(seen[seen.len() - 1]));
    }
    assert_eq!(seen, vec![0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 3.0]);
}

#[test]
fn from_a_fitted_scale_a_step_goes_to_the_next_level() {
    assert_eq!(zoom_in(1.2499), 1.5);
    assert_eq!(zoom_in(1.1), 1.25);
    assert_eq!(zoom_out(1.2501), 1.0);
    assert_eq!(zoom_out(1.3), 1.25);
}

#[test]
fn fit_width_fills_the_room_within_the_range() {
    assert_eq!(fit_width(600.0, 900.0), 1.5);
    assert!((fit_width(595.0, 400.0) - 0.672).abs() < 0.001);
    assert_eq!(fit_width(100.0, 1000.0), 3.0);
    assert_eq!(fit_width(2000.0, 100.0), 0.5);
    assert_eq!(fit_width(600.0, 0.0), 1.0);
    assert_eq!(scale_of(Zoom::Fit, 600.0, 900.0), 1.5);
    assert_eq!(scale_of(Zoom::Scale(2.0), 600.0, 900.0), 2.0);
}

#[test]
fn those_in_view_and_one_on_each_side() {
    assert_eq!(pages_near(&[4, 5], 10, 1), vec![3, 4, 5, 6]);
    assert_eq!(pages_near(&[1], 10, 1), vec![1, 2]);
    assert_eq!(pages_near(&[10], 10, 1), vec![9, 10]);
    assert_eq!(pages_near(&[7], 10, 2), vec![5, 6, 7, 8, 9]);
}

#[test]
fn before_anything_is_in_view_the_first_page_none_when_empty() {
    assert_eq!(pages_near(&[], 10, 1), vec![1]);
    assert_eq!(pages_near(&[], 0, 1), Vec::<u32>::new());
    assert_eq!(pages_near(&[12], 3, 1), vec![1]);
}

#[test]
fn a_page_to_go_to_stays_within_the_document() {
    let pages: Vec<u32> = [(0.0, 5), (3.0, 5), (9.0, 5), (2.6, 5), (1.0, 0)]
        .iter()
        .map(|(p, c)| clamp_page(*p, *c))
        .collect();
    assert_eq!(pages, vec![1, 3, 5, 3, 1]);
}

#[test]
fn a_page_is_rasterised_at_the_device_pixel_ratio() {
    assert_eq!(raster_size(200.0, 100.0, 1.5, 1.0), (300, 150));
    assert_eq!(raster_size(200.0, 100.0, 1.5, 2.0), (600, 300));
    assert_eq!(raster_size(200.0, 100.0, 1.0, 0.5), (200, 100));
}
