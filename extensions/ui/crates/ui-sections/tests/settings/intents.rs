// What a press asks of the host, and what it changes at once.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::settings::{
    Change, Device, Held, SettingsAnswer, SettingsAsked, SettingsCapability, SettingsIntent,
    SettingsNoticeTitle, SettingsProblem, SettingsRequest, SettingsSection, SettingsState, Sheet,
    ThemeChoice, enter,
};

use super::{Fake, NOTHING, UNSETTLED, at, instance, withheld};

#[test]
fn a_phone_is_not_offered_the_keyboard_shortcuts_and_a_desktop_is() {
    let phone = SettingsState::on(Device::PHONE).sections();
    assert!(!phone.contains(&SettingsSection::Shortcuts));
    assert_eq!(phone.len(), SettingsSection::ALL.len() - 1);
    let desktop = SettingsState::on(Device::DESKTOP).sections();
    assert_eq!(desktop, SettingsSection::ALL);
}

#[test]
fn entering_reads_every_offered_page_and_marks_each_as_on_its_way() {
    let mut fake = Fake {
        state: SettingsState::on(Device::PHONE),
        ..Fake::default()
    };
    enter(&mut fake, Locale::Nl);
    assert_eq!(fake.state.locale, Locale::Nl);
    assert_eq!(fake.asked.len(), 9);
    assert!(
        fake.asked
            .contains(&SettingsRequest::Read(SettingsSection::Servers))
    );
    assert!(
        !fake
            .asked
            .contains(&SettingsRequest::Read(SettingsSection::Shortcuts))
    );
    assert_eq!(fake.state.servers, Held::Reading);
}

#[test]
fn opening_a_page_shows_it_and_reads_it_again() {
    let mut fake = Fake::phone();
    let asked = fake.press(SettingsIntent::Open(SettingsSection::Appearance));
    assert_eq!(fake.state.open, Some(SettingsSection::Appearance));
    assert_eq!(
        asked,
        [
            SettingsRequest::Show(Some(SettingsSection::Appearance)),
            SettingsRequest::Read(SettingsSection::Appearance),
        ]
    );
    assert!(
        fake.state.look.ready().is_some(),
        "the facts shown stay while it reads"
    );
}

#[test]
fn a_page_the_device_is_not_offered_does_not_open() {
    let mut fake = Fake::phone();
    let asked = fake.press(SettingsIntent::Open(SettingsSection::Shortcuts));
    assert_eq!(asked, NOTHING);
    assert_eq!(fake.state.open, None);
}

#[test]
fn back_closes_the_sheet_then_the_page_then_leaves() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::Open(SettingsSection::Account));
    fake.press(SettingsIntent::AskSignOut);
    assert_eq!(fake.state.sheet, Some(Sheet::SignOut));
    assert_eq!(fake.press(SettingsIntent::Back), NOTHING);
    assert_eq!(fake.state.sheet, None);
    assert_eq!(
        fake.press(SettingsIntent::Back),
        [SettingsRequest::Show(None)]
    );
    assert_eq!(fake.state.open, None);
    assert_eq!(fake.press(SettingsIntent::Back), [SettingsRequest::Leave]);
}

#[test]
fn a_choice_is_drawn_at_once_and_handed_to_the_host_under_a_ticket() {
    let mut fake = Fake::phone();
    let change = Change::Scheme(ThemeChoice::Dark);
    let asked = fake.press(SettingsIntent::Set(change.clone()));
    assert_eq!(
        fake.state.look.ready().map(|l| l.scheme),
        Some(ThemeChoice::Dark)
    );
    assert!(fake.state.saving(&change));
    let [
        SettingsRequest::Keep {
            ticket,
            change: sent,
        },
    ] = asked.as_slice()
    else {
        panic!("one choice to keep, got {asked:?}");
    };
    assert_eq!(*sent, change);
    fake.hear(SettingsAnswer::Kept(*ticket));
    assert!(!fake.state.saving(&change));
    assert_eq!(fake.state.notice, None);
}

#[test]
fn the_choice_already_held_asks_nothing() {
    let mut fake = Fake::phone();
    let asked = fake.press(SettingsIntent::Set(Change::Scheme(ThemeChoice::System)));
    assert_eq!(asked, NOTHING);
    assert_eq!(fake.state.pending, UNSETTLED);
}

#[test]
fn a_choice_the_host_withholds_is_put_back_with_its_reason() {
    let mut fake = Fake::phone();
    fake.withholds = true;
    fake.press(SettingsIntent::Set(Change::Language(Locale::Fr)));
    assert_eq!(
        fake.state.look.ready().map(|l| l.language),
        Some(Locale::En)
    );
    assert_eq!(fake.state.locale, Locale::En);
    assert_eq!(fake.state.pending, UNSETTLED);
    let notice = fake.state.notice.expect("the refusal is said");
    assert_eq!(notice.title, SettingsNoticeTitle::Save);
    assert_eq!(notice.problem, withheld(SettingsCapability::Language));
    assert!(
        fake.state
            .problem_text(notice.problem)
            .contains("this phone"),
        "the reason names the device"
    );
}

#[test]
fn a_choice_on_a_page_not_read_yet_changes_nothing() {
    let mut fake = Fake::phone();
    let asked = fake.press(SettingsIntent::Set(Change::Model(Some(at("opus")))));
    assert_eq!(asked, NOTHING);
    assert_eq!(fake.state.pending, UNSETTLED);
}

#[test]
fn the_next_press_clears_the_last_notice() {
    let mut fake = Fake::phone();
    fake.withholds = true;
    fake.press(SettingsIntent::Set(Change::Push(false)));
    assert!(fake.state.notice.is_some());
    fake.press(SettingsIntent::CloseSheet);
    assert_eq!(fake.state.notice, None);
}

#[test]
fn the_instances_sheet_asks_for_the_instances_and_the_active_one_only_closes_it() {
    let mut fake = Fake::phone();
    assert_eq!(
        fake.press(SettingsIntent::ShowInstances),
        [SettingsRequest::Instances]
    );
    assert_eq!(fake.state.sheet, Some(Sheet::Instances));
    fake.hear(SettingsAnswer::Instances(vec![
        instance("acme", true),
        instance("beta", false),
    ]));
    assert_eq!(fake.press(SettingsIntent::SwitchTo(at("acme"))), NOTHING);
    assert_eq!(fake.state.sheet, None);
    fake.press(SettingsIntent::ShowInstances);
    assert_eq!(
        fake.press(SettingsIntent::SwitchTo(at("beta"))),
        [SettingsRequest::Switch(at("beta"))]
    );
    assert!(fake.state.busy);
    assert_eq!(fake.state.switching, Some(at("beta")));
}

#[test]
fn an_empty_address_is_refused_before_the_host_is_asked() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::AddInstance);
    assert_eq!(fake.press(SettingsIntent::SubmitInstance), NOTHING);
    assert_eq!(fake.state.sheet_problem, Some(SettingsProblem::Address));
    "  beta.example ".clone_into(&mut fake.state.address.text);
    assert_eq!(
        fake.press(SettingsIntent::SubmitInstance),
        [SettingsRequest::Discover("beta.example".to_owned())]
    );
    assert_eq!(fake.state.sheet_problem, None);
    fake.hear(SettingsAnswer::Refused {
        asked: SettingsAsked::Discover,
        problem: withheld(SettingsCapability::AddInstance),
    });
    assert!(!fake.state.busy);
    assert_eq!(
        fake.state.sheet,
        Some(Sheet::AddInstance),
        "the sheet stays to say why"
    );
    assert_eq!(
        fake.state.sheet_problem,
        Some(withheld(SettingsCapability::AddInstance))
    );
}

#[test]
fn signing_out_asks_first_and_is_sent_once() {
    let mut fake = Fake::phone();
    assert_eq!(fake.press(SettingsIntent::AskSignOut), NOTHING);
    assert_eq!(
        fake.press(SettingsIntent::ConfirmSignOut),
        [SettingsRequest::SignOut]
    );
    assert_eq!(
        fake.press(SettingsIntent::ConfirmSignOut),
        NOTHING,
        "one sign-out in flight"
    );
}

#[test]
fn the_diagnostics_copied_hold_the_build_and_the_instance() {
    let mut fake = Fake::phone();
    let asked = fake.press(SettingsIntent::CopyDiagnostics);
    assert_eq!(
        asked,
        [SettingsRequest::Copy(
            "Version 0.87.0\nBuild ios 70\nCore 0.87.0\nInstance acme.example".to_owned()
        )]
    );
    fake.hear(SettingsAnswer::Copied);
    assert!(fake.state.copied);
}
