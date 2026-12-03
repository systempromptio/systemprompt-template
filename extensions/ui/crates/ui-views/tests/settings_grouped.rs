// Settings as grouped pages, drawn from the section's state: the list with
// each page's value, a choice as a checked row, a switch, a page the host
// withheld saying why with no retry, a failed read offering one, and the
// sheet that asks before signing out.

use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::settings::{
    AboutFacts, AccountFacts, Change, Device, Held, Look, PushFacts, PushPermission,
    SettingsCapability, SettingsIntent, SettingsProblem, SettingsSection, SettingsState, Sheet,
    SyncState, ThemeChoice,
};
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, col};
use systemprompt_ui_views::settings::grouped::{
    GroupedHost, settings_page, settings_root, settings_sheet, summary,
};

use crate::views_support::{BRAND, COMPACT, find, has, read, run, tokens};

struct App {
    state: SettingsState,
    sent: Vec<SettingsIntent>,
}

const HOST: GroupedHost<App> = GroupedHost {
    send: |app, intent| app.sent.push(intent),
    address: |app| &mut app.state.address,
};

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let page = match app.state.open {
        Some(section) => settings_page(t, &app.state, section, HOST),
        None => settings_root(t, &app.state, HOST),
    };
    let sheet = settings_sheet(t, &app.state, HOST).map(|sheet| {
        col()
            .key("settings-sheet")
            .role("dialog")
            .label(sheet.title)
            .w_full()
            .children(sheet.body)
    });
    col().key("host").w_full().child(page).children(sheet)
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

fn open(state: SettingsState, section: Option<SettingsSection>) -> Runtime<App> {
    let mut state = state;
    state.open = section;
    let app = App {
        state,
        sent: Vec::new(),
    };
    run(app, view, COMPACT, false)
}

fn tap(rt: &mut Runtime<App>, key: &str) {
    systemprompt_ui_views::components::theme::rune::motion_gate::Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<App>) -> Vec<SettingsIntent> {
    read(rt, |app| app.sent.clone())
}

#[test]
fn the_list_shows_every_offered_page_with_the_value_it_holds() {
    let state = phone();
    assert_eq!(
        summary(&state, SettingsSection::Appearance).as_deref(),
        Some("System")
    );
    assert_eq!(
        summary(&state, SettingsSection::Notifications).as_deref(),
        Some("On")
    );
    assert_eq!(summary(&state, SettingsSection::Models), None);
    let mut rt = open(state, None);
    assert!(has(&rt, "section-about"));
    assert!(!has(&rt, "section-shortcuts"), "a phone has no keyboard");
    assert_eq!(find(&rt, "section-appearance").role, "link");
    tap(&mut rt, "section-appearance");
    assert_eq!(
        sent(&mut rt),
        [SettingsIntent::Open(SettingsSection::Appearance)]
    );
}

#[test]
fn a_choice_is_a_checked_row_and_a_switch_hands_over_the_other_value() {
    let mut rt = open(phone(), Some(SettingsSection::Appearance));
    assert_eq!(find(&rt, "scheme-system").role, "radio");
    assert_eq!(
        find(&rt, "scheme-system").label.as_deref(),
        Some("System, chosen")
    );
    assert!(
        has(&rt, "group-scheme-note"),
        "a footnote says what System is"
    );
    tap(&mut rt, "scheme-dark");
    assert_eq!(
        sent(&mut rt),
        [SettingsIntent::Set(Change::Scheme(ThemeChoice::Dark))]
    );
    let mut rt = open(phone(), Some(SettingsSection::Notifications));
    assert_eq!(find(&rt, "push").role, "switch");
    tap(&mut rt, "push");
    assert_eq!(sent(&mut rt), [SettingsIntent::Set(Change::Push(false))]);
}

#[test]
fn a_withheld_page_says_why_without_a_retry_and_a_failed_read_offers_one() {
    let mut state = phone();
    state.models = Held::Refused(SettingsProblem::Withheld {
        capability: SettingsCapability::Models,
    });
    state.servers = Held::Refused(SettingsProblem::Offline);
    let rt = open(state.clone(), Some(SettingsSection::Models));
    let reason = find(&rt, "reason").label.clone().unwrap_or_default();
    assert!(reason.contains("this phone"), "{reason}");
    assert!(!has(&rt, "retry"));
    let mut rt = open(state, Some(SettingsSection::Servers));
    tap(&mut rt, "retry");
    assert_eq!(sent(&mut rt), [SettingsIntent::Retry]);
}

#[test]
fn signing_out_stands_apart_and_its_sheet_names_the_instance() {
    let mut rt = open(phone(), Some(SettingsSection::Account));
    assert!(has(&rt, "group-sign-out"), "its own group");
    assert!(!has(&rt, "settings-sheet"));
    tap(&mut rt, "sign-out");
    assert_eq!(sent(&mut rt), [SettingsIntent::AskSignOut]);
    let mut state = phone();
    state.sheet = Some(Sheet::SignOut);
    let mut rt = open(state, Some(SettingsSection::Account));
    assert_eq!(
        find(&rt, "settings-sheet").label.as_deref(),
        Some("Sign out of Acme?")
    );
    tap(&mut rt, "confirm-sign-out");
    tap(&mut rt, "sheet-cancel");
    assert_eq!(
        sent(&mut rt),
        [SettingsIntent::ConfirmSignOut, SettingsIntent::CloseSheet]
    );
}

#[test]
fn the_instances_sheet_checks_the_active_one_and_offers_another() {
    let mut state = phone();
    state.sheet = Some(Sheet::Instances);
    state.instances = vec![systemprompt_ui_sections::settings::InstanceRow {
        id: RowRef("acme".to_owned()),
        name: "Acme".to_owned(),
        address: "acme.example".to_owned(),
        active: true,
    }];
    let mut rt = open(state, Some(SettingsSection::Account));
    assert_eq!(
        find(&rt, "instance-acme").label.as_deref(),
        Some("Acme, chosen")
    );
    tap(&mut rt, "add-instance");
    assert_eq!(sent(&mut rt), [SettingsIntent::AddInstance]);
}
