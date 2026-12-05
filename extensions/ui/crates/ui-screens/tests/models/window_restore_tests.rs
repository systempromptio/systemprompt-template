use systemprompt_ui_screens::window_restore::{
    MIN_HEIGHT, MIN_WIDTH, Rect, SidebarRestore, WindowRestore,
};

const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn saved(frame: Rect) -> WindowRestore {
    WindowRestore {
        frame,
        maximised: false,
        sidebar: SidebarRestore {
            width: 260.0,
            open: true,
        },
        route: Some("settings/general".to_owned()),
    }
}

const PRIMARY: Rect = rect(0.0, 0.0, 1920.0, 1080.0);
const RIGHT: Rect = rect(1920.0, 0.0, 2560.0, 1440.0);

#[test]
fn a_frame_inside_a_display_is_kept() {
    let frame = rect(100.0, 80.0, 1200.0, 800.0);
    assert_eq!(saved(frame).clamp_to_screen(&[PRIMARY]), frame);
}

#[test]
fn a_frame_on_a_display_that_is_gone_moves_to_the_primary() {
    let frame = rect(2200.0, 100.0, 1200.0, 800.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[PRIMARY]),
        rect(720.0, 100.0, 1200.0, 800.0)
    );
}

#[test]
fn a_frame_far_off_every_display_lands_on_the_primary() {
    let frame = rect(-9000.0, -9000.0, 1000.0, 700.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[PRIMARY, RIGHT]),
        rect(0.0, 0.0, 1000.0, 700.0)
    );
}

#[test]
fn a_frame_keeps_the_display_it_overlaps_most() {
    let frame = rect(1800.0, 200.0, 1000.0, 700.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[PRIMARY, RIGHT]),
        rect(1920.0, 200.0, 1000.0, 700.0)
    );
}

#[test]
fn a_frame_hanging_off_an_edge_is_pulled_inside() {
    let frame = rect(1500.0, 900.0, 800.0, 600.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[PRIMARY]),
        rect(1120.0, 480.0, 800.0, 600.0)
    );
}

#[test]
fn a_frame_below_the_minimum_grows_to_it() {
    let frame = rect(50.0, 50.0, 300.0, 200.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[PRIMARY]),
        rect(50.0, 50.0, MIN_WIDTH, MIN_HEIGHT)
    );
}

#[test]
fn a_frame_larger_than_its_display_shrinks_to_it() {
    let frame = rect(0.0, 0.0, 3000.0, 2000.0);
    assert_eq!(saved(frame).clamp_to_screen(&[PRIMARY]), PRIMARY);
}

#[test]
fn a_display_smaller_than_the_minimum_keeps_the_minimum_at_its_origin() {
    let small = rect(0.0, 0.0, 640.0, 400.0);
    let frame = rect(10.0, 10.0, 900.0, 600.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[small]),
        rect(0.0, 0.0, MIN_WIDTH, MIN_HEIGHT)
    );
}

#[test]
fn with_no_display_known_only_the_minimum_applies() {
    let frame = rect(-50.0, 7000.0, 100.0, 100.0);
    assert_eq!(
        saved(frame).clamp_to_screen(&[]),
        rect(-50.0, 7000.0, MIN_WIDTH, MIN_HEIGHT)
    );
}

#[test]
fn the_restore_round_trips_through_json() {
    let restore = WindowRestore {
        maximised: true,
        ..saved(rect(1.0, 2.0, 800.0, 600.0))
    };
    let text = serde_json::to_string(&restore).expect("serialises");
    let back: WindowRestore = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, restore);
}
