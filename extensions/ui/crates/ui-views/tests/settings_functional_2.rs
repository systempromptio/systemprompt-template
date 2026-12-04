use systemprompt_ui_sections::settings::{
    AboutFacts, AccountFacts, Device, Held, Look, PushFacts, PushPermission, SettingsIntent,
    SettingsProblem, SettingsSection, SettingsState, SyncState,
};
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, Runtime, col};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::settings::grouped::{GroupedHost, settings_page, settings_root};
use systemprompt_ui_views::settings::{
    SECTION_HEADING, SettingsCatalog, SettingsIntent as PageIntent, SettingsSection as Page,
};

use crate::settings_functional::{WINDOW, assert_fits, intents, open, opened, tab_to};
use crate::settings_host::view;
use crate::views_support::{BRAND, find, focused, has, press, read, run, tokens};

struct App {
    state: SettingsState,
    sent: Vec<SettingsIntent>,
}

const HOST: GroupedHost<App> = GroupedHost {
    send: |app, intent| app.sent.push(intent),
    address: |app| &mut app.state.address,
};

fn grouped(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let page = app.state.open.map_or_else(
        || settings_root(t, &app.state, HOST),
        |section| settings_page(t, &app.state, section, HOST),
    );
    col().key("host").w_full().child(page)
}

fn phone() -> SettingsState {
    let mut state = SettingsState::on(Device::PHONE);
    state.account = Held::Ready(AccountFacts {
        user: Some("Ada".to_owned()),
        organisation: None,
        instance: "Acme".to_owned(),
        address: "acme.example".to_owned(),
        sync: SyncState::Synced,
    });
    state.look = Held::Ready(Look::default());
    state.push = Held::Ready(PushFacts {
        permission: PushPermission::Granted,
        on: true,
        categories: Vec::new(),
    });
    state.about = Held::Ready(AboutFacts {
        version: "0.87.0".to_owned(),
        build: "ios 70".to_owned(),
        core: "0.87.0".to_owned(),
    });
    state
}

fn phone_at(state: SettingsState, section: Option<SettingsSection>) -> Runtime<App> {
    let mut state = state;
    state.open = section;
    let app = App {
        state,
        sent: Vec::new(),
    };
    run(app, grouped, WINDOW, false)
}

#[test]
fn a_failed_read_says_its_cause_and_its_retry_answers_space() {
    let mut app = opened(Page::Account);
    app.load = PageLoad::Failed {
        cause: "The instance did not answer".to_owned(),
    };
    let mut rt = run(app, view, WINDOW, false);
    assert!(has(&rt, SECTION_HEADING), "the page keeps its title");
    let state = find(&rt, "settings-failed");
    assert!(
        format!("{:?} {:?}", state.label, state.description).contains("did not answer"),
        "the callout says the cause"
    );
    assert!(!has(&rt, "account"), "no stale content under the failure");
    tab_to(&mut rt, "settings-retry");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), [PageIntent::RetryLoad]);
}

#[test]
fn loading_draws_its_status_placeholders_in_the_page() {
    let mut app = opened(Page::About);
    app.load = PageLoad::Loading;
    let rt = run(app, view, WINDOW, false);
    assert_eq!(find(&rt, "settings-loading").role, "status");
    assert!(has(&rt, "settings-loading-row-0"));
    assert!(!has(&rt, "copy-diagnostics"));
}

#[test]
fn empty_models_servers_agents_and_skills_are_muted_status_lines() {
    let mut app = opened(Page::Models);
    app.models = Vec::new();
    let rt = run(app, view, WINDOW, false);
    assert_eq!(find(&rt, "models-empty").role, "status");
    assert!(!has(&rt, "models"));
    for (page, empties) in [
        (Page::Servers, &["servers-empty"][..]),
        (Page::Agents, &["agents-empty", "skills-empty"][..]),
    ] {
        let mut app = opened(page);
        app.catalog = SettingsCatalog::default();
        let rt = run(app, view, WINDOW, false);
        for key in empties {
            assert_eq!(find(&rt, key).role, "status", "{key}");
        }
        assert_fits(&rt, WINDOW);
    }
}

#[test]
fn notifications_updates_and_shortcuts_without_content_draw_their_designed_empty_state() {
    let rt = open(Page::Notifications);
    assert!(has(&rt, "notifications-none"));
    assert!(has(&rt, "group-notifications"));
    let rt = open(Page::Updates);
    assert!(has(&rt, "updates-off"));
    assert!(!has(&rt, "update-action"));
    let mut app = opened(Page::Shortcuts);
    app.search = systemprompt_ui_views::components::theme::rune::TextEdit::new("zzzz none");
    let rt = run(app, view, WINDOW, false);
    assert!(has(&rt, "shortcuts-empty"));
}

#[test]
fn the_grouped_root_lists_its_pages_and_space_opens_the_focused_one() {
    let mut rt = phone_at(phone(), None);
    assert!(has(&rt, "settings-root"));
    assert_eq!(find(&rt, "section-appearance").role, "link");
    tab_to(&mut rt, "section-appearance");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(
        read(&mut rt, |app| app.sent.clone()),
        [SettingsIntent::Open(SettingsSection::Appearance)]
    );
}

#[test]
fn the_grouped_scheme_reads_its_chosen_row_and_space_picks_another() {
    let mut rt = phone_at(phone(), Some(SettingsSection::Appearance));
    assert!(has(&rt, "settings-page-appearance"));
    assert_eq!(
        find(&rt, "scheme-system").label.as_deref(),
        Some("System, chosen")
    );
    assert_ne!(
        find(&rt, "scheme-dark").label.as_deref(),
        Some("Dark, chosen")
    );
    tab_to(&mut rt, "scheme-dark");
    assert_eq!(focused(&rt).as_deref(), Some("scheme-dark"));
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(read(&mut rt, |app| app.sent.len()), 1);
}

#[test]
fn no_grouped_page_is_wider_than_its_cards_or_the_window() {
    for section in [
        None,
        Some(SettingsSection::Account),
        Some(SettingsSection::About),
    ] {
        let rt = phone_at(phone(), section);
        assert_fits(&rt, WINDOW);
    }
}

#[test]
fn a_grouped_failed_page_offers_a_retry_and_a_withheld_one_does_not() {
    let mut state = phone();
    state.servers = Held::Refused(SettingsProblem::Offline);
    let mut rt = phone_at(state, Some(SettingsSection::Servers));
    assert!(has(&rt, "reason"));
    tab_to(&mut rt, "retry");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(
        read(&mut rt, |app| app.sent.clone()),
        [SettingsIntent::Retry]
    );
    let mut state = phone();
    state.models = Held::Refused(SettingsProblem::Withheld {
        capability: systemprompt_ui_sections::settings::SettingsCapability::Models,
    });
    let rt = phone_at(state, Some(SettingsSection::Models));
    assert!(has(&rt, "reason"));
    assert!(!has(&rt, "retry"));
}
