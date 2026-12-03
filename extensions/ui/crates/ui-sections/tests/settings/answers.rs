// What the host heard back, taken in.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::settings::{
    Change, Held, Look, SettingsAnswer, SettingsAsked, SettingsCapability, SettingsIntent,
    SettingsNoticeTitle, SettingsProblem, SettingsRequest, SettingsSection, Sheet,
};

use super::{Fake, at, withheld};

#[test]
fn a_page_the_host_cannot_read_holds_the_reason_and_names_the_device() {
    let mut fake = Fake::phone();
    fake.hear(SettingsAnswer::Refused {
        asked: SettingsAsked::Read(SettingsSection::Servers),
        problem: withheld(SettingsCapability::Servers),
    });
    assert_eq!(
        fake.state.servers,
        Held::Refused(withheld(SettingsCapability::Servers))
    );
    let problem = fake
        .state
        .refusal(SettingsSection::Servers)
        .expect("the page says why");
    let said = fake.state.problem_text(problem);
    assert!(said.contains("never on this phone"), "{said}");
}

#[test]
fn the_look_read_sets_the_language_the_section_speaks() {
    let mut fake = Fake::phone();
    fake.hear(SettingsAnswer::Look(Look {
        language: Locale::Es,
        ..Look::default()
    }));
    assert_eq!(fake.state.locale, Locale::Es);
}

#[test]
fn a_refused_sign_out_keeps_the_question_open_with_its_reason() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::AskSignOut);
    fake.press(SettingsIntent::ConfirmSignOut);
    fake.hear(SettingsAnswer::Refused {
        asked: SettingsAsked::SignOut,
        problem: SettingsProblem::Offline,
    });
    assert_eq!(fake.state.sheet, Some(Sheet::SignOut));
    assert!(!fake.state.busy);
    assert_eq!(fake.state.sheet_problem, Some(SettingsProblem::Offline));
    assert_eq!(
        fake.press(SettingsIntent::ConfirmSignOut),
        [SettingsRequest::SignOut],
        "it can be tried again"
    );
}

#[test]
fn signing_out_closes_the_sheet_and_the_page() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::Open(SettingsSection::Account));
    fake.press(SettingsIntent::AskSignOut);
    fake.press(SettingsIntent::ConfirmSignOut);
    fake.hear(SettingsAnswer::SignedOut);
    assert_eq!(fake.state.sheet, None);
    assert_eq!(fake.state.open, None);
    assert!(!fake.state.busy);
}

#[test]
fn a_switch_reads_every_page_again() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::ShowInstances);
    fake.press(SettingsIntent::SwitchTo(at("beta")));
    let asked = fake.hear(SettingsAnswer::Switched);
    assert_eq!(fake.state.sheet, None);
    assert_eq!(asked.len(), 9);
    assert!(asked.contains(&SettingsRequest::Read(SettingsSection::Account)));
}

#[test]
fn what_cannot_be_copied_or_opened_is_a_notice_with_its_reason() {
    let mut fake = Fake::phone();
    fake.press(SettingsIntent::CopyDiagnostics);
    fake.hear(SettingsAnswer::Refused {
        asked: SettingsAsked::Copy,
        problem: withheld(SettingsCapability::Clipboard),
    });
    let notice = fake.state.notice.expect("said");
    assert_eq!(notice.title, SettingsNoticeTitle::Copy);
    assert!(!fake.state.copied);
    fake.press(SettingsIntent::OpenLicences);
    fake.hear(SettingsAnswer::Refused {
        asked: SettingsAsked::Licences,
        problem: withheld(SettingsCapability::Licences),
    });
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(SettingsNoticeTitle::Open)
    );
}

#[test]
fn a_late_answer_for_a_ticket_already_refused_changes_nothing() {
    let mut fake = Fake::phone();
    fake.withholds = true;
    let asked = fake.press(SettingsIntent::Set(Change::Push(false)));
    let [SettingsRequest::Keep { ticket, .. }] = asked.as_slice() else {
        panic!("one choice to keep, got {asked:?}");
    };
    let before = fake.state.push.clone();
    fake.hear(SettingsAnswer::Kept(*ticket));
    fake.hear(SettingsAnswer::Unkept {
        ticket: *ticket,
        problem: SettingsProblem::NotKept,
    });
    assert_eq!(fake.state.push, before, "nothing is put back twice");
}
