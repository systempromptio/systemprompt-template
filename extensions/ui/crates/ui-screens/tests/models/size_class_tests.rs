use systemprompt_ui_screens::size_class::{COMPACT_BELOW, SizeClass, WIDE_FROM};

#[test]
fn widths_under_six_hundred_are_compact() {
    assert_eq!(SizeClass::from_width(0.0), SizeClass::Compact);
    assert_eq!(SizeClass::from_width(599.9), SizeClass::Compact);
    assert!(SizeClass::from_width(320.0).is_compact());
}

#[test]
fn the_compact_threshold_itself_is_regular() {
    assert!((COMPACT_BELOW - 600.0).abs() < f32::EPSILON);
    assert_eq!(SizeClass::from_width(600.0), SizeClass::Regular);
    assert_eq!(SizeClass::from_width(1199.9), SizeClass::Regular);
}

#[test]
fn widths_from_twelve_hundred_are_wide() {
    assert!((WIDE_FROM - 1200.0).abs() < f32::EPSILON);
    assert_eq!(SizeClass::from_width(1200.0), SizeClass::Wide);
    assert_eq!(SizeClass::from_width(f32::INFINITY), SizeClass::Wide);
}

#[test]
fn a_width_that_is_not_a_number_is_compact() {
    assert_eq!(SizeClass::from_width(f32::NAN), SizeClass::Compact);
}

#[test]
fn the_classes_order_by_room() {
    assert!(SizeClass::Compact < SizeClass::Regular);
    assert!(SizeClass::Regular < SizeClass::Wide);
}
