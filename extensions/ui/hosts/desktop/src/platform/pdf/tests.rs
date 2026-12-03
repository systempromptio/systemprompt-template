//! Ports of dynwork `test/views/drive/pdf.test.ts` (the arithmetic cases).

use super::zoom::{pages_near, raster_size};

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
fn a_page_is_rasterised_at_the_device_pixel_ratio() {
    assert_eq!(raster_size(200.0, 100.0, 1.5, 1.0), (300, 150));
    assert_eq!(raster_size(200.0, 100.0, 1.5, 2.0), (600, 300));
    assert_eq!(raster_size(200.0, 100.0, 1.0, 0.5), (200, 100));
}

#[test]
fn a_page_past_the_pixel_budget_shrinks_and_keeps_its_shape() {
    assert_eq!(raster_size(1000.0, 1000.0, 10.0, 1.0), (5793, 5793));
    let (width, height) = raster_size(2384.0, 3370.0, 3.0, 2.0);
    assert!(u64::from(width) * u64::from(height) <= 33_600_000);
    let shape = f64::from(height) / f64::from(width);
    assert!((shape - 3370.0 / 2384.0).abs() < 0.001);
}
