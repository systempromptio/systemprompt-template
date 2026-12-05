//! The Messages destination drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::strings::{BizWords as W, say, word};
use super::{
    AuthorKind, BrowseRow, BrowseView, CardKind, CardView, ConversationClass, ConversationRow,
    DirectoryRow, InviteeRow, MessageLine, MessageProblem, MessagesEdits, MessagesHost,
    MessagesIntent, MessagesModel, NewGroupView, PartyKind, SystemCode, ThreadAccess, ThreadView,
    TurnBudget, messages_page,
};
use crate::governance::PageLoad;
use crate::transcript::RowRef;

pub(super) const WINDOW: (f32, f32) = (1280.0, 800.0);
pub(super) const SCALE: f32 = 2.0;

pub(super) fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

#[derive(Default)]
pub(super) struct Probe {
    pub(super) locale: Locale,
    pub(super) text: TextEdit,
}

const fn text(held: &mut Probe) -> &mut TextEdit {
    &mut held.text
}

pub(super) fn label(state: Probe, view: fn(&Probe, &mut Cx<Probe>) -> El, key: &str) -> String {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.label)
        .unwrap_or_default()
}

fn ignore_messages(_: &mut Probe, _: MessagesIntent) {}

fn messages(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = MessagesModel {
        locale: held.locale,
        load: PageLoad::Ready,
        people_load: PageLoad::Ready,
        ..MessagesModel::default()
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

pub(super) const fn edits(held: &Probe) -> MessagesEdits<'_> {
    MessagesEdits {
        draft: &held.text,
        name: &held.text,
        opening: &held.text,
        search: &held.text,
    }
}

pub(super) const fn host() -> MessagesHost<Probe> {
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

pub(super) fn full(locale: Locale) -> MessagesModel {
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

pub(super) fn thread(held: &Probe, _: &mut Cx<Probe>) -> El {
    messages_page(
        tokens(),
        &full(held.locale),
        edits(held),
        host(),
        SizeClass::Regular,
    )
}

fn compose(held: &Probe, _: &mut Cx<Probe>) -> El {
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

fn browsing(held: &Probe, _: &mut Cx<Probe>) -> El {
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

fn empty_browse(held: &Probe, _: &mut Cx<Probe>) -> El {
    let model = MessagesModel {
        browse: Some(BrowseView {
            load: PageLoad::Ready,
            groups: Vec::new(),
        }),
        ..full(held.locale)
    };
    messages_page(tokens(), &model, edits(held), host(), SizeClass::Regular)
}

pub(super) fn held(locale: Locale) -> Probe {
    Probe {
        locale,
        ..Probe::default()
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
        assert_ne!(label(held(locale), thread, "message-m-agent").len(), 0);
        assert_ne!(label(held(locale), thread, "message-m-card").len(), 0);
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
