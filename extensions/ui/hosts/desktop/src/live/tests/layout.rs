//! The person's layout: top or side tabs chosen from the host's methods
//! and from Settings > Appearance reach the drawn frame, are written to the
//! window file (and put back when the write fails) and come back on a
//! relaunch; the caption row's project switcher, palette and details
//! toggle are drawn at Regular on a session page and send their intents.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::{TabLayout, TimelineWidth};
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::settings::{Pref, SaveState};

use super::super::effect::Listed;
use super::super::layout::{SavedTabs, SavedWidth, set_pref};
use super::super::{Effect, Event, LiveApp, Start, view};
use super::sessions::row;
use super::{account, signed_in};

// Why: a window under 1200 pt is Regular, where the caption row is the
// tab strip (or the caption over side tabs) and there is no drawer.
const REGULAR: (f32, f32) = (1000.0, 800.0);

fn laid_out(layout: TabLayout) -> LiveApp {
    let mut app = on_a_session();
    app.set_tab_layout(layout);
    app.take_effects();
    app
}

fn on_a_session() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    app.on(Event::Started(Ok(row(3, 30))));
    app.take_effects();
    app
}

fn drawn(app: LiveApp) -> Runtime<LiveApp> {
    capture::start(app, view::view, BRAND_SCHEME[0], REGULAR)
}

fn has(rt: &Runtime<LiveApp>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn press(rt: &mut Runtime<LiveApp>, key: &str) {
    let Some(e) = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    else {
        panic!("the window draws no {key}");
    };
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    capture::settle(rt);
}

fn read<T: Default>(rt: &mut Runtime<LiveApp>, f: fn(&LiveApp) -> T) -> T {
    let mut got = T::default();
    rt.update(|s, _| got = f(s));
    got
}

#[test]
fn side_tabs_replace_the_top_strip_and_back() {
    let mut rt = drawn(on_a_session());
    assert!(has(&rt, "tabs"), "top tabs draw no tab strip");
    assert!(!has(&rt, "side-tabs"), "top tabs draw the side strip");
    rt.update(|s, _| s.set_tab_layout(TabLayout::SideTabs));
    capture::settle(&mut rt);
    assert!(has(&rt, "side-tabs"), "side tabs draw no side strip");
    assert!(has(&rt, "side-tab-list"));
    assert!(!has(&rt, "tabs"), "side tabs still draw the top strip");
    rt.update(|s, _| s.toggle_tab_layout());
    capture::settle(&mut rt);
    assert!(has(&rt, "tabs"));
    assert!(!has(&rt, "side-tabs"));
}

#[test]
fn a_tab_layout_is_written_and_comes_back_on_a_relaunch() {
    let mut app = on_a_session();
    app.set_tab_layout(TabLayout::SideTabs);
    assert_eq!(app.layout().tabs, TabLayout::SideTabs);
    assert_eq!(app.settings.saves.get("tabs"), SaveState::Saving);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.layout.tabs == SavedTabs::Side
    ));
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get("tabs"), SaveState::Saved);
    assert_eq!(app.prefs().layout.tabs, SavedTabs::Side);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.layout().tabs, TabLayout::SideTabs);
}

#[test]
fn the_same_choice_writes_nothing_and_a_failed_write_is_put_back() {
    let mut app = on_a_session();
    app.set_tab_layout(TabLayout::TopTabs);
    assert!(app.take_effects().is_empty());
    app.set_tab_layout(TabLayout::SideTabs);
    app.take_effects();
    app.on(Event::PrefsSaved(Err("the disk is full".to_owned())));
    assert_eq!(app.layout().tabs, TabLayout::TopTabs);
    assert!(matches!(
        app.settings.saves.get("tabs"),
        SaveState::Refused { cause } if cause.contains("full")
    ));
}

#[test]
fn a_settings_change_reaches_the_frame_and_the_reading() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Tabs(TabLayout::SideTabs));
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Wide));
    set_pref(&mut app, Pref::WrapCode(false));
    assert_eq!(app.frame_layout().tabs, TabLayout::SideTabs);
    assert_eq!(app.frame_layout().timeline, TimelineWidth::Wide);
    assert!(!app.layout().wrap_code);
    assert_eq!(app.prefs().layout.timeline, SavedWidth::Wide);
    assert!(!app.prefs().layout.wrap_code);
    let rt = drawn(app);
    assert!(has(&rt, "side-tabs"));
    assert!(!has(&rt, "tabs"));
}

#[test]
fn a_choice_this_window_does_not_apply_is_refused_not_saved() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::FontSize(2));
    assert!(app.take_effects().is_empty());
    assert!(matches!(
        app.settings.saves.get("font-size"),
        SaveState::Refused { .. }
    ));
}

#[test]
fn the_side_strip_folds_with_the_sidebar() {
    let app = laid_out(TabLayout::SideTabs);
    assert!(app.frame_layout().side_open);
    let mut rt = drawn(app);
    press(&mut rt, "side-tabs-toggle");
    assert!(!read(&mut rt, |s| s.frame_layout().side_open));
}

#[test]
fn the_caption_row_reaches_the_switcher_the_palette_and_the_details() {
    for layout in [TabLayout::TopTabs, TabLayout::SideTabs] {
        let app = laid_out(layout);
        assert!(app.inspector_offered());
        let before = app.inspector;
        let mut rt = drawn(app);
        for key in ["project-switcher", "open-palette", "toggle-inspector"] {
            assert!(has(&rt, key), "{layout:?} at Regular draws no {key}");
        }
        press(&mut rt, "toggle-inspector");
        assert_ne!(read(&mut rt, |s| s.inspector), before);
        let mut rt = drawn(laid_out(layout));
        press(&mut rt, "open-palette");
        assert!(read(&mut rt, |s| s.palette.is_open()));
        let mut rt = drawn(laid_out(layout));
        press(&mut rt, "project-switcher");
        assert!(read(&mut rt, |s| s.picker.kind() == Some(PickerKind::Project)));
    }
}
