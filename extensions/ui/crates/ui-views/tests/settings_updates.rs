// Settings > Updates: the version and channel, the two switches each
// handing its new value to the host, and the one button whose words and
// intent follow the update's phase; without the host's access the section
// says this build does not update itself.

use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass, UpdateLine, UpdateView};
use systemprompt_ui_views::governance::GovernanceIntent;
use systemprompt_ui_views::settings::{
    SettingsExtras, SettingsHost, SettingsIntent, SettingsModel, SettingsOffers, SettingsSection,
    UpdatesAccess, settings_with,
};

use crate::settings_host::{self, SettingsApp};
use crate::views_support::{BRAND, REGULAR, find, has, read, run};

struct Updates {
    app: SettingsApp,
    view: UpdateView,
    auto: bool,
    notes: bool,
    sent: Vec<FrameIntent>,
    support: u32,
}

fn frame(s: &mut Updates, intent: FrameIntent) {
    s.sent.push(intent);
}

fn settings_intent(s: &mut Updates, intent: SettingsIntent) {
    s.app.intents.push(intent);
}

fn governance(_: &mut Updates, _: GovernanceIntent) {}

fn view(s: &Updates, _: &mut Cx<Updates>) -> El {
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
        send: settings_intent,
        governance,
        permission: |s| &mut s.app.draft.permission,
        pattern: |s| &mut s.app.draft.pattern,
        search: |s| &mut s.app.search,
    };
    let extras = SettingsExtras {
        prefs: None,
        updates: Some(UpdatesAccess {
            view: &s.view,
            auto_download: s.auto,
            release_notes: s.notes,
            frame,
            set_auto_download: |s, on| s.auto = on,
            set_release_notes: |s, on| s.notes = on,
            cohort: Some("early".to_owned()),
            support: Some(|s| s.support += 1),
            more: Vec::new(),
        }),
        ..SettingsExtras::default()
    };
    settings_with(a.tokens(), &model, a.size, host, &extras)
}

fn open(line: UpdateLine) -> Runtime<Updates> {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Updates);
    let state = Updates {
        app,
        view: UpdateView {
            current: "0.87.0".to_owned(),
            channel: "canary".to_owned(),
            line,
            error: None,
            notes: false,
            snoozed: false,
        },
        auto: true,
        notes: true,
        sent: Vec::new(),
        support: 0,
    };
    run(state, view, REGULAR, false)
}

fn tap(rt: &mut Runtime<Updates>, key: &str) {
    systemprompt_ui_views::components::theme::rune::motion_gate::Run::tap(rt, key);
    rt.frame(0.0);
}

#[test]
fn without_the_hosts_access_the_section_says_the_build_does_not_update() {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(SettingsSection::Updates);
    let rt = run(app, settings_host::view, REGULAR, false);
    assert!(has(&rt, "updates-off"));
    assert!(!has(&rt, "update-action"));
}

#[test]
fn the_section_shows_the_version_channel_and_both_switches() {
    let rt = open(UpdateLine::UpToDate);
    assert_eq!(
        find(&rt, "fact-update-version").label.as_deref(),
        Some("Version: 0.87.0")
    );
    assert_eq!(
        find(&rt, "fact-update-channel").label.as_deref(),
        Some("Channel: canary")
    );
    assert!(has(&rt, "update-auto-download") && has(&rt, "update-release-notes"));
}

#[test]
fn the_switches_hand_their_new_value_to_the_host() {
    let mut rt = open(UpdateLine::UpToDate);
    tap(&mut rt, "update-auto-download");
    tap(&mut rt, "update-release-notes");
    assert_eq!(read(&mut rt, |s| (s.auto, s.notes)), (false, false));
}

#[test]
fn the_button_follows_the_phase() {
    let cases = [
        (
            UpdateLine::Idle,
            "Check now",
            Some(FrameIntent::CheckForUpdates),
        ),
        (
            UpdateLine::Available {
                version: "0.87.1".to_owned(),
            },
            "Download update",
            Some(FrameIntent::UpdateDownload),
        ),
        (
            UpdateLine::Downloading {
                version: "0.87.1".to_owned(),
                received: 1,
                total: 4,
            },
            "Downloading 25%",
            None,
        ),
        (
            UpdateLine::Ready {
                version: "0.87.1".to_owned(),
            },
            "Restart to update",
            Some(FrameIntent::UpdateRestart),
        ),
    ];
    for (line, words, intent) in cases {
        let mut rt = open(line.clone());
        let button = find(&rt, "update-action");
        assert_eq!(button.label.as_deref(), Some(words), "{line:?}");
        tap(&mut rt, "update-action");
        let sent = read(&mut rt, |s| s.sent.clone());
        assert_eq!(sent.last(), intent.as_ref(), "{line:?}");
    }
}

#[test]
fn unavailable_updates_say_why_and_offer_no_disabled_button() {
    let rt = open(UpdateLine::Disabled("off".to_owned()));
    assert!(has(&rt, "updates-why") && !has(&rt, "update-action"));
}

fn rect(rt: &Runtime<Updates>, key: &str) -> [f32; 4] {
    find(rt, key).rect
}

#[test]
fn each_fact_is_drawn_once_and_the_rollout_group_joins_them() {
    let rt = open(UpdateLine::UpToDate);
    for key in [
        "fact-update-version",
        "fact-update-channel",
        "fact-update-cohort",
    ] {
        let n = rt
            .elements()
            .iter()
            .filter(|e| e.key.as_deref() == Some(key))
            .count();
        assert_eq!(n, 1, "{key}");
    }
    assert_eq!(
        find(&rt, "fact-update-cohort").label.as_deref(),
        Some("Rollout group: early")
    );
}

#[test]
fn support_sits_beside_the_button_at_the_leading_edge() {
    let mut rt = open(UpdateLine::UpToDate);
    let (action, support) = (rect(&rt, "update-action"), rect(&rt, "update-support"));
    assert!(
        support[0] >= action[0] + action[2],
        "Support follows the button"
    );
    assert!((support[1] - action[1]).abs() < 2.0, "on one line");
    tap(&mut rt, "update-support");
    assert_eq!(read(&mut rt, |s| s.support), 1);
}

#[test]
fn a_switch_row_reads_label_over_description_with_the_switch_trailing() {
    let rt = open(UpdateLine::UpToDate);
    for key in ["update-auto-download", "update-release-notes"] {
        let words = rect(&rt, &format!("{key}-words"));
        let description = rect(&rt, &format!("{key}-description"));
        let (switch, row) = (rect(&rt, key), rect(&rt, &format!("{key}-row")));
        assert!(
            description[1] > words[1],
            "{key}: description under the label"
        );
        assert!(
            switch[0] >= words[0] + words[2],
            "{key}: switch beside the words"
        );
        assert!(
            ((switch[0] + switch[2]) - (row[0] + row[2])).abs() < 0.5,
            "{key}: switch at the row edge"
        );
    }
}
