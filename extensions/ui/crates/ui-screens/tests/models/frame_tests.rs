use std::path::Path;

use systemprompt_ui_screens::frame::{FrameModel, MainArea, Route, TitleBarModel};

use crate::support::id;

#[test]
fn session_route_without_a_current_session_shows_home() {
    let frame = FrameModel::<u8>::new(false, false, true, &Route::Session, None);
    assert_eq!(frame.main, MainArea::Home);
    assert!(!frame.gated);
    assert!(frame.sidebar_open);
}

#[test]
fn session_route_with_a_current_session_shows_it() {
    let current = id(1);
    let frame = FrameModel::<u8>::new(false, false, false, &Route::Session, Some(&current));
    assert_eq!(frame.main, MainArea::Session(current));
}

#[test]
fn settings_and_screens_ignore_the_current_session() {
    let current = id(1);
    let route = Route::<u8>::Settings {
        page: Some("general".to_owned()),
    };
    let settings = FrameModel::new(false, false, true, &route, Some(&current));
    assert_eq!(
        settings.main,
        MainArea::Settings {
            page: Some("general".to_owned())
        }
    );
    let screen = FrameModel::new(false, false, true, &Route::Screen(7_u8), Some(&current));
    assert_eq!(screen.main, MainArea::Screen(7));
}

#[test]
fn the_gate_covers_while_signed_out_or_held() {
    assert!(FrameModel::<u8>::new(true, false, true, &Route::Session, None).gated);
    assert!(FrameModel::<u8>::new(false, true, true, &Route::Session, None).gated);
}

#[test]
fn title_bar_without_a_project_offers_to_open_one() {
    let bar = TitleBarModel::new(true, None, 0, true);
    assert_eq!(bar.project, None);
    assert_eq!(bar.projects, 0);
    assert!(!bar.signed_in);
}

#[test]
fn title_bar_names_the_open_project() {
    let bar = TitleBarModel::new(false, Some(("demo", Path::new("/work/demo"))), 3, false);
    let project = bar.project.unwrap();
    assert_eq!(project.name, "demo");
    assert_eq!(project.directory, Path::new("/work/demo"));
    assert_eq!(bar.projects, 3);
    assert!(bar.signed_in);
    assert!(!bar.sidebar_open);
}
