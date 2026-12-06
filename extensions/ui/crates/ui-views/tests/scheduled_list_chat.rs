// Create with chat beside New task over the list: a press sends the intent
// that starts a chat with the setup prompt, the palette names it, both
// buttons draw at every size, and the prompt and label read in every
// language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::list::{SCHEDULED_NEW_CHAT_KEY, scheduled_list_bindings};
use systemprompt_ui_views::scheduled::proposals::setup_prompt;

use crate::scheduled_list_host::{ScheduledApp, view};
use crate::views_support::{BRAND, REGULAR, has, read, run, sizes};

const LOCALES: [Locale; 4] = [Locale::En, Locale::Es, Locale::Fr, Locale::Nl];

#[test]
fn create_with_chat_sends_the_chat_intent() {
    let mut rt = run(
        ScheduledApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    Run::tap(&mut rt, SCHEDULED_NEW_CHAT_KEY);
    rt.frame(0.0);
    let sent = read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, vec![ScheduledIntent::CreateWithChat]);
}

#[test]
fn create_with_chat_stands_beside_new_task_at_every_size() {
    for (size, window) in sizes() {
        let rt = run(ScheduledApp::new(BRAND, false, size), view, window, false);
        assert!(has(&rt, SCHEDULED_NEW_CHAT_KEY), "{size:?}");
        assert!(has(&rt, "scheduled-new"), "{size:?}");
    }
}

#[test]
fn create_with_chat_is_in_the_palette_in_every_language() {
    for locale in LOCALES {
        let named = scheduled_list_bindings(locale)
            .iter()
            .filter(|b| b.intent(None) == Some(ScheduledIntent::CreateWithChat))
            .count();
        assert!(named >= 1, "{locale:?}");
    }
}

#[test]
fn the_setup_prompt_reads_in_every_language() {
    let mut seen = Vec::new();
    for locale in LOCALES {
        let prompt = setup_prompt(locale);
        assert!(!prompt.trim().is_empty(), "{locale:?}");
        assert!(
            !seen.contains(&prompt),
            "{locale:?} repeats another language"
        );
        seen.push(prompt);
    }
}
