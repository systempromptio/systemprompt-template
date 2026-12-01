//! Tests for the window's frame memory: the off-screen guard, the key each
//! arrangement of displays is kept under, what a maximised or minimised
//! window records, the placement round trip and the file's.

use super::*;

const FIRST: (f32, f32) = (1280.0, 800.0);

const fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn laptop() -> Screen {
    Screen {
        bounds: rect(0.0, 0.0, 1512.0, 982.0),
        scale: 2.0,
        primary: true,
    }
}

fn monitor() -> Screen {
    Screen {
        bounds: rect(1512.0, -400.0, 2560.0, 1440.0),
        scale: 1.0,
        primary: false,
    }
}

fn saved(frame: Rect) -> Saved {
    Saved {
        frame,
        scale: 2.0,
        maximised: false,
        full_screen: false,
    }
}

#[test]
fn a_frame_on_a_connected_display_opens_where_it_was() {
    let on_laptop = rect(100.0, 80.0, 1000.0, 700.0);
    assert_eq!(
        guard_in(on_laptop, &[laptop()], FIRST, true),
        Some(Placement::AsSaved)
    );
    let on_monitor = rect(2000.0, 0.0, 1200.0, 900.0);
    assert_eq!(
        guard_in(on_monitor, &[laptop(), monitor()], FIRST, true),
        Some(Placement::AsSaved)
    );
}

#[test]
fn a_frame_on_a_display_that_is_gone_opens_centred_on_the_main_one() {
    let on_monitor = rect(2000.0, 0.0, 1200.0, 900.0);
    let centred = rect(116.0, 91.0, 1280.0, 800.0);
    assert_eq!(
        guard_in(on_monitor, &[laptop()], FIRST, true),
        Some(Placement::Centred(centred))
    );
}

#[test]
fn a_frame_mostly_off_every_display_opens_centred() {
    let hanging = rect(1100.0, 600.0, 1000.0, 700.0);
    assert!(matches!(
        guard_in(hanging, &[laptop()], FIRST, true),
        Some(Placement::Centred(_))
    ));
    let half_on = rect(1012.0, 100.0, 1000.0, 700.0);
    assert_eq!(
        guard_in(half_on, &[laptop()], FIRST, true),
        Some(Placement::AsSaved)
    );
}

#[test]
fn the_centred_frame_is_in_desktop_pixels_off_macos_and_fits_the_display() {
    let small = Screen {
        bounds: rect(0.0, 0.0, 1920.0, 1080.0),
        scale: 2.0,
        primary: true,
    };
    let far = rect(-5000.0, -5000.0, 900.0, 600.0);
    assert_eq!(
        guard_in(far, &[small], FIRST, false),
        Some(Placement::Centred(rect(0.0, 0.0, 1920.0, 1080.0)))
    );
    assert_eq!(
        guard_in(far, &[small], FIRST, true),
        Some(Placement::Centred(rect(320.0, 140.0, 1280.0, 800.0)))
    );
}

#[test]
fn a_broken_frame_opens_centred_and_no_display_moves_nothing() {
    assert!(matches!(
        guard_in(rect(f64::NAN, 0.0, 900.0, 600.0), &[laptop()], FIRST, true),
        Some(Placement::Centred(_))
    ));
    assert!(matches!(
        guard_in(rect(10.0, 10.0, 20.0, 20.0), &[laptop()], FIRST, true),
        Some(Placement::Centred(_))
    ));
    assert_eq!(
        guard_in(rect(10.0, 10.0, 900.0, 600.0), &[], FIRST, true),
        None
    );
}

#[test]
fn each_arrangement_has_its_own_key_whatever_the_display_order() {
    let alone = arrangement(&[laptop()]);
    let docked = arrangement(&[laptop(), monitor()]);
    assert_ne!(alone, docked);
    assert_eq!(docked, arrangement(&[monitor(), laptop()]));
}

#[test]
fn a_maximised_or_full_screen_window_keeps_the_frame_it_returns_to() {
    let mut frames = Frames::default();
    let plain = rect(50.0, 50.0, 900.0, 700.0);
    assert!(frames.record("a", saved(plain), false));
    let zoomed = Saved {
        frame: rect(0.0, 0.0, 1512.0, 982.0),
        maximised: true,
        ..saved(plain)
    };
    assert!(frames.record("a", zoomed, false));
    assert_eq!(
        frames.last_saved(),
        Some(Saved {
            frame: plain,
            maximised: true,
            ..saved(plain)
        })
    );
    let restore_rect = Saved {
        frame: rect(60.0, 60.0, 800.0, 600.0),
        maximised: true,
        ..saved(plain)
    };
    assert!(frames.record("a", restore_rect, true));
    assert_eq!(
        frames.last_saved().map(|s| s.frame),
        Some(rect(60.0, 60.0, 800.0, 600.0))
    );
    assert!(
        !frames.record("a", restore_rect, true),
        "the same state is no change"
    );
}

#[test]
fn each_arrangement_keeps_its_frame_and_the_last_one_seen_opens_first() {
    let mut frames = Frames::default();
    frames.record("alone", saved(rect(0.0, 0.0, 900.0, 700.0)), false);
    frames.record("docked", saved(rect(1600.0, 0.0, 1400.0, 900.0)), false);
    assert_eq!(frames.last.as_deref(), Some("docked"));
    assert_eq!(
        frames.by_arrangement["alone"].frame,
        rect(0.0, 0.0, 900.0, 700.0)
    );
    frames.record("docked", saved(rect(1.0, 1.0, 10.0, 10.0)), false);
    assert_eq!(
        frames.by_arrangement["docked"].frame,
        rect(1600.0, 0.0, 1400.0, 900.0),
        "a broken frame is not kept"
    );
}

#[test]
fn a_minimised_window_records_nothing() {
    let p = WindowPlacement {
        content_size: (1800, 1400),
        scale: 2.0,
        minimized: true,
        ..WindowPlacement::default()
    };
    assert_eq!(from_placement_in(&p, true), None);
}

#[test]
fn a_saved_frame_reopens_at_the_placement_it_was_read_from() {
    let p = WindowPlacement {
        position: (400, 240),
        content_size: (2000, 1400),
        scale: 2.0,
        maximized: true,
        ..WindowPlacement::default()
    };
    for points in [true, false] {
        let read = from_placement_in(&p, points);
        let back = read.map(|s| placement_in(&s, points));
        assert_eq!(
            back,
            Some(WindowPlacement {
                content_position: (0, 0),
                ..p
            })
        );
    }
    assert_eq!(
        from_placement_in(&p, true).map(|s| s.frame),
        Some(rect(200.0, 120.0, 1000.0, 700.0))
    );
    assert_eq!(
        from_placement_in(&p, false).map(|s| s.frame),
        Some(rect(400.0, 240.0, 2000.0, 1400.0))
    );
}

#[test]
fn the_file_sits_in_state_round_trips_and_a_broken_one_reads_as_empty() -> std::io::Result<()> {
    let root = std::env::temp_dir().join(format!("harness-window-frames-{}", std::process::id()));
    let file = Frames::file(&root);
    assert_eq!(file, root.join("state").join("desktop-window-frames.json"));
    let mut frames = Frames::default();
    frames.record(
        "a",
        Saved {
            full_screen: true,
            ..saved(rect(-300.0, 20.0, 800.0, 600.0))
        },
        false,
    );
    frames.save(&file)?;
    assert_eq!(Frames::load(&file), frames);
    std::fs::write(&file, "not json")?;
    assert_eq!(Frames::load(&file), Frames::default());
    assert_eq!(Frames::load(&root.join("missing.json")), Frames::default());
    std::fs::remove_dir_all(&root)
}
