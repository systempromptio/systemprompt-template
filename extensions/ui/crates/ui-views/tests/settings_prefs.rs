// The appearance preferences the host holds: their defaults match the
// layout the frame draws today, each change lands on its own field, and
// every change names the save key its control shows Saving under.

use systemprompt_ui_views::frame::{LayoutPrefs, TabLayout, TimelineWidth};
use systemprompt_ui_views::settings::{
    DEFAULT_COLOUR_THEME, DEFAULT_ZOOM, FONT_STEPS, FollowUp, MotionPref, Pref, Prefs,
    SettingsExtras, ZOOM_STEPS,
};

use crate::settings_host::SettingsApp;

fn every() -> Vec<Pref> {
    vec![
        Pref::Tabs(TabLayout::SideTabs),
        Pref::Timeline(TimelineWidth::Wide),
        Pref::CollapseLong(false),
        Pref::WrapCode(false),
        Pref::ShowAgent(false),
        Pref::FollowUp(FollowUp::Queue),
        Pref::ColourTheme("nord".to_owned()),
        Pref::UiFont("Inter".to_owned()),
        Pref::CodeFont("JetBrains Mono".to_owned()),
        Pref::FontSize(2),
        Pref::Zoom(125),
        Pref::ReduceMotion(MotionPref::On),
    ]
}

#[test]
fn defaults_draw_the_window_as_it_is_today() {
    let prefs = Prefs::default();
    assert_eq!(prefs.layout, LayoutPrefs::default());
    assert_eq!(prefs.follow_up, FollowUp::Steer);
    assert_eq!(prefs.colour_theme, DEFAULT_COLOUR_THEME);
    assert!(prefs.ui_font.is_empty() && prefs.code_font.is_empty());
    assert_eq!(prefs.font_size, 0);
    assert_eq!(prefs.zoom, DEFAULT_ZOOM);
    assert!(ZOOM_STEPS.contains(&DEFAULT_ZOOM));
    assert!(FONT_STEPS.contains(&0));
    assert_eq!(prefs.reduce_motion, MotionPref::System);
    assert!(SettingsExtras::<SettingsApp>::default().prefs.is_none());
}

#[test]
fn each_change_lands_on_its_own_field() {
    let mut prefs = Prefs::default();
    for pref in every() {
        prefs.apply(pref);
    }
    assert_eq!(prefs.layout.tabs, TabLayout::SideTabs);
    assert_eq!(prefs.layout.timeline, TimelineWidth::Wide);
    assert!(!prefs.layout.collapse_long_messages);
    assert!(!prefs.layout.wrap_code);
    assert!(!prefs.layout.show_agent);
    assert_eq!(prefs.follow_up, FollowUp::Queue);
    assert_eq!(prefs.colour_theme, "nord");
    assert_eq!(prefs.ui_font, "Inter");
    assert_eq!(prefs.code_font, "JetBrains Mono");
    assert_eq!(prefs.font_size, 2);
    assert_eq!(prefs.zoom, 125);
    assert_eq!(prefs.reduce_motion, MotionPref::On);
}

#[test]
fn every_change_has_its_own_save_key() {
    let keys: Vec<&str> = every().iter().map(Pref::key).collect();
    for (i, key) in keys.iter().enumerate() {
        assert!(!key.is_empty());
        assert!(!keys[i + 1..].contains(key), "{key} is used twice");
    }
}

#[test]
fn reduce_motion_overrides_the_system_only_when_set() {
    for system in [false, true] {
        assert_eq!(MotionPref::System.reduced(system), system);
        assert!(MotionPref::On.reduced(system));
        assert!(!MotionPref::Off.reduced(system));
    }
}
