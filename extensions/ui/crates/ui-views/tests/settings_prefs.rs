// The appearance preferences the host holds, the conversation's own text
// size among them: their defaults match the
// layout the frame draws today, each change lands on its own field, and
// every change names the save key its control shows Saving under.

use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::frame::{LayoutPrefs, SizeClass, TimelineWidth};
use systemprompt_ui_views::settings::{
    CHAT_SIZES, ChatSize, ColourThemeId, DEFAULT_COLOUR_THEME, DEFAULT_ZOOM, FONT_STEPS, FollowUp,
    MotionPref, Pref, Prefs, PrefsAccess, SettingsExtras, SettingsHost, SettingsModel,
    SettingsOffers, SettingsSection, Shift, ZOOM_STEPS, settings_with,
};

use crate::settings_host::{self, SettingsApp};
use crate::views_support::{BRAND, find, read, run};

fn every() -> Vec<Pref> {
    vec![
        Pref::Timeline(TimelineWidth::Wide),
        Pref::CollapseLong(false),
        Pref::WrapCode(false),
        Pref::ShowAgent(false),
        Pref::FollowUp(FollowUp::Queue),
        Pref::ColourTheme(ColourThemeId::new("nord")),
        Pref::UiFont("Inter".to_owned()),
        Pref::CodeFont("JetBrains Mono".to_owned()),
        Pref::FontSize(2),
        Pref::ChatSize(ChatSize::Large),
        Pref::Zoom(125),
        Pref::ReduceMotion(MotionPref::On),
        Pref::SidebarPin("drive".to_owned(), false),
        Pref::SidebarMove("drive".to_owned(), Shift::Up),
    ]
}

#[test]
fn defaults_draw_the_window_as_it_is_today() {
    let prefs = Prefs::default();
    assert_eq!(prefs.layout, LayoutPrefs::default());
    assert_eq!(prefs.follow_up, FollowUp::Steer);
    assert_eq!(prefs.colour_theme.as_str(), DEFAULT_COLOUR_THEME);
    assert!(prefs.ui_font.is_empty() && prefs.code_font.is_empty());
    assert_eq!(prefs.font_size, 0);
    assert_eq!(prefs.chat_size, ChatSize::Normal);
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
    assert_eq!(prefs.layout.timeline, TimelineWidth::Wide);
    assert!(!prefs.layout.collapse_long_messages);
    assert!(!prefs.layout.wrap_code);
    assert!(!prefs.layout.show_agent);
    assert_eq!(prefs.follow_up, FollowUp::Queue);
    assert_eq!(prefs.colour_theme.as_str(), "nord");
    assert_eq!(prefs.ui_font, "Inter");
    assert_eq!(prefs.code_font, "JetBrains Mono");
    assert_eq!(prefs.font_size, 2);
    assert_eq!(prefs.chat_size, ChatSize::Large);
    assert_eq!(prefs.zoom, 125);
    assert_eq!(prefs.reduce_motion, MotionPref::On);
}

#[test]
fn every_change_has_its_own_save_key() {
    let keys: Vec<&str> = every().iter().map(Pref::key).collect();
    for (i, key) in keys.iter().enumerate() {
        assert_ne!(*key, "");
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

#[test]
fn a_chat_size_this_build_does_not_know_reads_normal() {
    for stored in [None, Some(""), Some("normal"), Some("huge"), Some("LARGE")] {
        assert_eq!(ChatSize::size(stored), ChatSize::Normal, "{stored:?}");
    }
    assert_eq!(ChatSize::size(Some("large")), ChatSize::Large);
    assert_eq!(ChatSize::size(Some("xlarge")), ChatSize::VeryLarge);
}

#[test]
fn normal_stores_nothing_and_every_other_size_reads_back() {
    assert_eq!(ChatSize::Normal.choice(), None);
    for size in CHAT_SIZES {
        assert_eq!(ChatSize::size(size.choice()), size);
    }
    let rungs: Vec<usize> = CHAT_SIZES.iter().map(|s| s.rungs()).collect();
    assert_eq!(rungs, [0, 1, 2]);
}

struct Chosen {
    app: SettingsApp,
    prefs: Prefs,
}

fn chosen_view(s: &Chosen, _: &mut Cx<Chosen>) -> El {
    let a = &s.app;
    let model = SettingsModel {
        offers: SettingsOffers {
            sections: &a.sections,
            brand: a.offer_brand,
        },
        section: a.section,
        load: a.load.clone(),
        account: &a.account,
        models: &a.models,
        default_model: a.default_model.clone(),
        rules: &a.rules,
        catalog: &a.catalog,
        draft: &a.draft,
        theme: a.theme,
        brand: a.brand,
        about: &a.about,
        search: &a.search,
        saves: &a.saves,
        reduced_motion: true,
    };
    let host = SettingsHost {
        send: |s: &mut Chosen, intent| settings_host::apply(&mut s.app, intent),
        governance: |_, _| {},
        permission: |s| &mut s.app.draft.permission,
        pattern: |s| &mut s.app.draft.pattern,
        search: |s| &mut s.app.search,
    };
    let extras = SettingsExtras {
        prefs: Some(PrefsAccess {
            prefs: s.prefs.clone(),
            themes: Vec::new(),
            brands_switchable: false,
            fonts: None,
            set: |s: &mut Chosen, pref| s.prefs.apply(pref),
            withheld: &[],
        }),
        ..SettingsExtras::default()
    };
    settings_with(a.tokens(), &model, a.size, host, &extras)
}

#[test]
fn the_chat_size_row_draws_three_sizes_with_the_current_one_chosen() {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Appearance);
    let mut prefs = Prefs::default();
    prefs.apply(Pref::ChatSize(ChatSize::Large));
    // Why: a window tall enough that the whole Appearance section is on
    // screen, so the tap lands on the option.
    let mut rt = run(Chosen { app, prefs }, chosen_view, (1280.0, 3000.0), false);
    assert_eq!(
        find(&rt, "chat-size").label.as_deref(),
        Some("Chat text size")
    );
    let words = ["Normal", "Large", "Very large"];
    for (i, said) in words.iter().enumerate() {
        let key = format!("chat-size-{i}");
        let option = find(&rt, &key);
        assert_eq!(option.label.as_deref(), Some(*said));
        let tree = rt.accessibility_json();
        let checked = option.item_selected
            || systemprompt_ui_tour::probe::keyed_node(&tree, &key)
                .is_some_and(|n| systemprompt_ui_tour::probe::has_state(n, "checked"));
        assert_eq!(checked, i == 1, "{said}");
    }
    Run::tap(&mut rt, "chat-size-2");
    rt.frame(0.0);
    let now = read(&mut rt, |s| s.prefs.chat_size);
    assert_eq!(now, ChatSize::VeryLarge);
}
