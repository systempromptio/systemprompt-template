// The composer's keys: Enter sends, Shift Enter makes a new line, Up on an
// empty draft edits the last message, Escape stops a running reply, and
// every intent has a key or a palette entry.

use std::mem::discriminant;

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime, TextEdit};
use systemprompt_ui_views::composer::{ComposerIntent, SendPhase, composer_bindings_in};
use systemprompt_ui_views::transcript::RowRef;

use crate::conv::{BRAND, DESKTOP, Run, SessionHost, run_at};

fn press(rt: &mut Runtime<SessionHost>, key: Key, shift: bool) {
    rt.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    });
    rt.frame(1.0 / 60.0);
}

fn focused(host: SessionHost) -> Runtime<SessionHost> {
    let mut rt = run_at(host, DESKTOP);
    Run::tap(&mut rt, "composer-input");
    rt.frame(1.0 / 60.0);
    rt
}

#[test]
fn enter_sends_and_shift_enter_does_not() {
    let mut host = SessionHost::new(BRAND, false);
    host.composer.draft = TextEdit::new("Add a test");
    let mut rt = focused(host);
    press(&mut rt, Key::Enter, true);
    rt.update(|h, _| assert!(h.c_intents.is_empty(), "Shift Enter is a new line"));
    press(&mut rt, Key::Enter, false);
    rt.update(|h, _| assert_eq!(h.c_intents, [ComposerIntent::Send]));
}

#[test]
fn enter_on_an_empty_draft_sends_nothing() {
    let mut rt = focused(SessionHost::new(BRAND, false));
    press(&mut rt, Key::Enter, false);
    rt.update(|h, _| assert_eq!(h.c_intents.len(), 0));
}

#[test]
fn up_on_an_empty_draft_edits_the_last_message() {
    let mut rt = focused(SessionHost::new(BRAND, false));
    press(&mut rt, Key::Up, false);
    rt.update(|h, _| assert_eq!(h.c_intents, [ComposerIntent::EditLast]));
}

#[test]
fn escape_stops_a_running_reply() {
    let mut host = SessionHost::new(BRAND, false);
    host.composer.phase = SendPhase::Streaming;
    let mut rt = focused(host);
    press(&mut rt, Key::Escape, false);
    rt.update(|h, _| assert_eq!(h.c_intents, [ComposerIntent::Stop]));
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let row = || RowRef("chip".to_owned());
    let all = [
        ComposerIntent::Send,
        ComposerIntent::Stop,
        ComposerIntent::EditLast,
        ComposerIntent::Attach,
        ComposerIntent::RemoveAttachment(row()),
        ComposerIntent::PickModel,
        ComposerIntent::UseSuggestion(row()),
        ComposerIntent::Dictate,
        ComposerIntent::Commands,
        ComposerIntent::Mentions,
        ComposerIntent::Command(row()),
        ComposerIntent::Mention(row()),
        ComposerIntent::PasteImage,
    ];
    let bound: Vec<_> = composer_bindings_in(Locale::En)
        .iter()
        .filter_map(|b| b.intent(Some(row())))
        .map(|i| discriminant(&i))
        .collect();
    for intent in &all {
        assert!(
            bound.contains(&discriminant(intent)),
            "{intent:?} is unbound"
        );
    }
}
