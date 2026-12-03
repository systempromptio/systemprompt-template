//! The Messages destination drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::strings::{BizWords as W, say, word};
use super::{
    AuthorKind, BrowseRow, BrowseView, CardKind, CardView, ConversationClass, ConversationRow,
    DirectoryRow, InviteeRow, MessageLine, MessageProblem, MessagesEdits, MessagesHost,
    MessagesIntent, MessagesModel, NewGroupView, PartyKind, SystemCode, ThreadAccess,
    ThreadProblem, ThreadView, TurnBudget, messages_page,
};
use crate::governance::PageLoad;
use crate::transcript::RowRef;

const WINDOW: (f32, f32) = (1280.0, 800.0);
const SCALE: f32 = 2.0;

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

#[derive(Default)]
struct Held {
    locale: Locale,
    text: TextEdit,
}

const fn text(held: &mut Held) -> &mut TextEdit {
    &mut held.text
}

fn label(state: Held, view: fn(&Held, &mut Cx<Held>) -> El, key: &str) -> String {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.label)
        .unwrap_or_default()
}

fn ignore_messages(_: &mut Held, _: MessagesIntent) {}

fn messages(held: &Held, _: &mut Cx<Held>) -> El {
    let model = MessagesModel {
        locale: held.locale,
        load: PageLoad::Ready,
        people_load: PageLoad::Ready,
        ..MessagesModel::default()
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

const fn edits(held: &Held) -> MessagesEdits<'_> {
    MessagesEdits {
        draft: &held.text,
        name: &held.text,
        opening: &held.text,
        search: &held.text,
    }
}

const fn host() -> MessagesHost<Held> {
    MessagesHost {
        send: ignore_messages,
        draft: text,
        name: text,
        opening: text,
        search: text,
    }
}

fn conversation(id: &str, kind: PartyKind, selected: bool) -> ConversationRow {
    ConversationRow {
        id: RowRef(id.to_owned()),
        title: id.to_owned(),
        unread: 2,
        selected,
        kind,
        avatar_id: id.to_owned(),
        public: true,
    }
}

fn person(id: &str, kind: PartyKind) -> DirectoryRow {
    DirectoryRow {
        id: RowRef(id.to_owned()),
        name: id.to_owned(),
        handle: id.to_owned(),
        kind,
        selected: false,
    }
}

fn message(id: &str, author_kind: AuthorKind) -> MessageLine {
    MessageLine {
        id: RowRef(id.to_owned()),
        author: id.to_owned(),
        author_kind,
        body: id.to_owned(),
        when: id.to_owned(),
        ..MessageLine::default()
    }
}

fn full(locale: Locale) -> MessagesModel {
    let card = MessageLine {
        card: Some(CardView {
            id: RowRef("card".to_owned()),
            kind: CardKind::Document,
            title: "card".to_owned(),
            openable: true,
        }),
        mine: true,
        ..message("m-card", AuthorKind::Person)
    };
    let system = MessageLine {
        system: Some(SystemCode::TurnBudgetSpent),
        ..message("m-system", AuthorKind::System)
    };
    MessagesModel {
        locale,
        load: PageLoad::Ready,
        people_load: PageLoad::Ready,
        groups: vec![conversation("g", PartyKind::Group, true)],
        direct: vec![conversation("d", PartyKind::Person, false)],
        agents: vec![conversation("a", PartyKind::Agent, false)],
        agent_conversations: vec![conversation("ac", PartyKind::Group, false)],
        people: vec![
            person("p", PartyKind::Person),
            person("bot", PartyKind::Agent),
        ],
        thread: Some(ThreadView {
            id: RowRef("g".to_owned()),
            known: true,
            title: "g".to_owned(),
            class: ConversationClass::AgentOnly,
            access: ThreadAccess::Reader,
            members: "3".to_owned(),
            turns: Some(TurnBudget {
                left: 0,
                spent: true,
            }),
            thinking: true,
            load: PageLoad::Ready,
            messages: vec![message("m-agent", AuthorKind::Agent), system, card],
            ..ThreadView::default()
        }),
        ..MessagesModel::default()
    }
}

fn thread(held: &Held, _: &mut Cx<Held>) -> El {
    messages_page(
        tokens(),
        &full(held.locale),
        edits(held),
        host(),
        SizeClass::Regular,
    )
}

fn compose(held: &Held, _: &mut Cx<Held>) -> El {
    let model = MessagesModel {
        compose: Some(NewGroupView {
            invitees: vec![InviteeRow {
                id: RowRef("p".to_owned()),
                name: "p".to_owned(),
                handle: "p".to_owned(),
                kind: PartyKind::Agent,
                checked: true,
            }],
            failed: Some(MessageProblem::Generic),
            ..NewGroupView::default()
        }),
        ..full(held.locale)
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn browsing(held: &Held, _: &mut Cx<Held>) -> El {
    let model = MessagesModel {
        browse: Some(BrowseView {
            load: PageLoad::Ready,
            groups: vec![BrowseRow {
                id: RowRef("b".to_owned()),
                name: "b".to_owned(),
                members: 4,
                joined: false,
            }],
        }),
        ..full(held.locale)
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn empty_browse(held: &Held, _: &mut Cx<Held>) -> El {
    let model = MessagesModel {
        browse: Some(BrowseView {
            load: PageLoad::Ready,
            groups: Vec::new(),
        }),
        ..full(held.locale)
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn held(locale: Locale) -> Held {
    Held {
        locale,
        ..Held::default()
    }
}

#[test]
fn the_conversations_speak_each_language() {
    let want = [
        (Locale::En, "No groups yet."),
        (Locale::Es, word(Locale::Es, W::NoGroups)),
        (Locale::Fr, word(Locale::Fr, W::NoGroups)),
        (Locale::Nl, word(Locale::Nl, W::NoGroups)),
    ];
    for (locale, empty) in want {
        assert_eq!(
            label(held(locale), messages, "messages-groups-empty"),
            empty
        );
        assert_eq!(
            label(held(locale), messages, "messages-direct-empty"),
            word(locale, W::NoDirect)
        );
        assert_eq!(
            label(held(locale), messages, "messages-agents-empty"),
            word(locale, W::NoAgents)
        );
        assert_eq!(
            label(held(locale), messages, "messages-agent-conversations-empty"),
            word(locale, W::NoAgentConversations)
        );
        assert_eq!(
            label(held(locale), messages, "people-list-empty"),
            word(locale, W::NoPeople)
        );
    }
}

#[test]
fn the_thread_speaks_each_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(
            label(held(locale), thread, "message-m-system"),
            word(locale, W::SystemTurnBudgetSpent)
        );
        assert_eq!(
            label(held(locale), thread, "thread-reader-notice"),
            word(locale, W::ReaderNotice)
        );
        assert_eq!(
            label(held(locale), thread, "thread-turns-left"),
            say(locale, W::TurnsLeft, &[("count", "0")])
        );
        assert_eq!(
            label(held(locale), thread, "thread-thinking"),
            say(locale, W::AgentThinking, &[("name", "g")])
        );
        assert!(!label(held(locale), thread, "message-m-agent").is_empty());
        assert!(!label(held(locale), thread, "message-m-card").is_empty());
    }
}

#[test]
fn the_new_group_form_speaks_each_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(
            label(held(locale), compose, "new-group"),
            word(locale, W::NewGroup)
        );
        assert_eq!(
            label(held(locale), compose, "new-group-failed"),
            word(locale, W::ErrGeneric)
        );
    }
}

#[test]
fn the_browse_list_speaks_each_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(
            label(held(locale), browsing, "browse"),
            word(locale, W::BrowseGroups)
        );
        assert_eq!(
            label(held(locale), empty_browse, "browse-groups-empty"),
            word(locale, W::NoPublicGroups)
        );
    }
}

fn with_thread(locale: Locale, change: fn(&mut ThreadView)) -> MessagesModel {
    let mut model = full(locale);
    if let Some(thread) = model.thread.as_mut() {
        change(thread);
    }
    model
}

fn refillable(held: &Held, _: &mut Cx<Held>) -> El {
    let model = with_thread(held.locale, |t| t.can_refill = true);
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn confirming(held: &Held, _: &mut Cx<Held>) -> El {
    let model = with_thread(held.locale, |t| {
        t.access = ThreadAccess::Member;
        t.class = ConversationClass::Group;
        t.can_leave = true;
        t.confirm_leave = true;
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn missing_thread(held: &Held, _: &mut Cx<Held>) -> El {
    let model = with_thread(held.locale, |t| t.problem = Some(ThreadProblem::Forbidden));
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn unknown_thread(held: &Held, _: &mut Cx<Held>) -> El {
    let model = with_thread(held.locale, |t| {
        t.known = false;
        t.access = ThreadAccess::Member;
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn earlier(held: &Held, _: &mut Cx<Held>) -> El {
    let model = with_thread(held.locale, |t| {
        t.has_earlier = true;
        if let Some(card) = t.messages.iter_mut().find_map(|m| m.card.as_mut()) {
            card.kind = CardKind::Session;
            card.openable = false;
        }
    });
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

fn present(state: Held, view: fn(&Held, &mut Cx<Held>) -> El, key: &str) -> bool {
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
