// The composer's mic: in send's place on home and in a conversation while
// the draft is empty, a touch target with its name, starting and stopping
// the device's dictation with a selection tap, tinted with a pulsing mark
// while listening, and gone while a reply streams.

use systemprompt_ui_phone::components::theme::rune::{Haptic, TextEdit};
use systemprompt_ui_phone::platform::Effect;
use systemprompt_ui_phone::{DictationReport, DictationStop, PhoneState, Screen};

use systemprompt_ui_sections::conversation::ConversationIntent;
use systemprompt_ui_sections::conversation::transcript::Turn;

use crate::support::{
    COMPACT, TOUCH, assert_labelled, assert_touch, find, has, open, open_chat, reply, run,
    signed_in, tap, with_agents,
};

fn home() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state
}

fn conversation() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Chat);
    open_chat(&mut state, vec![reply("Fixed.", true)]);
    state
}

#[test]
fn the_mic_takes_sends_place_on_home_and_in_a_conversation() {
    let makers: [fn() -> PhoneState; 2] = [home, conversation];
    for make in makers {
        let rt = run(make(), COMPACT, false);
        let mic = find(&rt, "dictate");
        assert_eq!(mic.role, "button");
        assert_eq!(mic.label.as_deref(), Some("Dictate"));
        assert!(
            mic.rect[2] + 0.5 >= TOUCH && mic.rect[3] + 0.5 >= TOUCH,
            "{:?}",
            mic.rect
        );
        assert!(!has(&rt, "send"), "the mic stands where send goes");
        assert_labelled(&rt);
        assert_touch(&rt);
    }
}

#[test]
fn a_draft_brings_send_back_and_a_streaming_reply_shows_stop() {
    let mut drafted = conversation();
    drafted.conversation.draft = TextEdit::new("Fix the build");
    let rt = run(drafted, COMPACT, false);
    assert!(has(&rt, "send") && !has(&rt, "dictate"));
    let mut streaming = conversation();
    open(&mut streaming).turn = Turn::Streaming;
    let rt = run(streaming, COMPACT, false);
    assert!(has(&rt, "stop") && !has(&rt, "dictate"));
}

#[test]
fn tapping_the_mic_starts_then_stops_dictation() {
    let (mut state, platform) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "dictate");
    assert!(rt.state.listening);
    assert_eq!(platform.effects(), vec![Effect::DictationStarted]);
    assert!(rt.take_haptics().contains(&Haptic::Selection));
    let mic = find(&rt, "dictate");
    assert_eq!(mic.label.as_deref(), Some("Stop dictation"));
    assert_eq!(
        find(&rt, "dictation-listening").label.as_deref(),
        Some("Listening")
    );
    assert_labelled(&rt);
    assert_touch(&rt);
    tap(&mut rt, "dictate");
    assert!(!rt.state.listening);
    assert_eq!(
        platform.effects(),
        vec![Effect::DictationStarted, Effect::DictationStopped]
    );
    assert!(!has(&rt, "dictation-listening"));
}

#[test]
fn listening_follows_the_recogniser_and_ends_with_a_send() {
    let (mut state, platform) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state.dictation(DictationReport::Listening {
        heard: "fix".to_owned(),
    });
    assert!(state.listening);
    state.dictation(DictationReport::Heard {
        words: "fix the build".to_owned(),
    });
    assert!(!state.listening);
    state.start_dictation();
    state.dictation(DictationReport::Stopped {
        reason: DictationStop::NothingHeard,
    });
    assert!(!state.listening);
    state.start_dictation();
    state.conversation.draft = TextEdit::new("Fix the build");
    state.conversation_intent(ConversationIntent::Send);
    assert!(!state.listening);
    assert_eq!(
        platform.effects().last(),
        Some(&Effect::Haptic(systemprompt_ui_phone::HapticKind::Commit))
    );
    assert!(platform.effects().contains(&Effect::DictationStopped));
}

#[test]
fn listening_with_a_draft_keeps_the_mic_to_stop() {
    let mut state = conversation();
    state.conversation.draft = TextEdit::new("Fix");
    state.listening = true;
    let rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, "dictate").label.as_deref(),
        Some("Stop dictation")
    );
    assert!(!has(&rt, "send"));
}

#[test]
fn words_settled_after_a_send_do_not_land_in_the_next_message() {
    let (mut state, _platform) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state.start_dictation();
    state.conversation.draft = TextEdit::new("Fix the build");
    state.conversation_intent(ConversationIntent::Send);
    state.dictation(DictationReport::Heard {
        words: "fix the build".to_owned(),
    });
    assert_eq!(
        state.conversation.draft.text, "Fix the build",
        "the late words are dropped"
    );
    assert!(!state.listening);
    state.conversation.draft = TextEdit::new("");
    state.start_dictation();
    state.dictation(DictationReport::Heard {
        words: "and the docs".to_owned(),
    });
    assert_eq!(state.conversation.draft.text, "and the docs");
}
