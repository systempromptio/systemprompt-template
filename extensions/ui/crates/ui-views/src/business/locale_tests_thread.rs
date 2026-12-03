//! The open thread's states in each language: who may continue or leave,
//! a thread that cannot be read, one not known yet, and earlier messages.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};

use super::locale_tests::{Probe, SCALE, WINDOW, edits, full, held, host, label, thread, tokens};
use super::strings::{BizWords as W, say, word};
use super::{
    CardKind, ConversationClass, MessagesModel, ThreadAccess, ThreadProblem, ThreadView,
    messages_page,
};
use systemprompt_ui_components::size_class::SizeClass;

fn with_thread(locale: Locale, change: fn(&mut ThreadView)) -> MessagesModel {
    let mut model = full(locale);
    if let Some(thread) = model.thread.as_mut() {
        change(thread);
    }
    model
}

fn refillable(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = with_thread(held.locale, |t| t.can_refill = true);
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn confirming(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = with_thread(held.locale, |t| {
        t.access = ThreadAccess::Member;
        t.class = ConversationClass::Group;
        t.can_leave = true;
        t.confirm_leave = true;
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn missing_thread(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = with_thread(held.locale, |t| t.problem = Some(ThreadProblem::Forbidden));
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn unknown_thread(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = with_thread(held.locale, |t| {
        t.known = false;
        t.access = ThreadAccess::Member;
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn earlier(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = with_thread(held.locale, |t| {
        t.has_earlier = true;
        if let Some(card) = t.messages.iter_mut().find_map(|m| m.card.as_mut()) {
            card.kind = CardKind::Session;
            card.openable = false;
        }
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn present(state: Probe, view: fn(&Probe, &mut Cx<Probe>) -> El, key: &str) -> bool {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .any(|e| e.key.as_deref() == Some(key))
}

#[test]
fn continue_is_offered_only_to_who_may_refill() {
    assert!(!present(held(Locale::En), thread, "thread-continue"));
    assert!(present(held(Locale::En), refillable, "thread-continue"));
}

#[test]
fn leaving_a_group_asks_first() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(
            label(held(locale), confirming, "thread-leave-ask"),
            say(locale, W::LeaveConfirm, &[("name", "g")])
        );
        assert!(present(held(locale), confirming, "thread-leave-cancel"));
        assert!(!present(held(locale), confirming, "thread-leave"));
    }
}

#[test]
fn a_thread_that_cannot_be_read_says_why_and_offers_a_way_back() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(
            label(held(locale), missing_thread, "thread-missing-why"),
            word(locale, W::ThreadForbidden)
        );
        assert!(present(held(locale), missing_thread, "thread-missing-back"));
        assert!(!present(held(locale), missing_thread, "message-composer"));
    }
}

#[test]
fn a_thread_not_known_yet_draws_no_composer() {
    assert!(!present(
        held(Locale::En),
        unknown_thread,
        "message-composer"
    ));
    assert!(!present(held(Locale::En), unknown_thread, "thread-join"));
}

#[test]
fn earlier_messages_and_a_session_held_elsewhere_are_said() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(present(held(locale), earlier, "thread-earlier"));
        assert!(!present(held(locale), thread, "thread-earlier"));
        assert!(present(held(locale), earlier, "message-m-card-card"));
    }
}
