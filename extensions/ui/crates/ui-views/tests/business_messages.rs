// The Messages destination drawn from a plain model: each press hands the
// host the intent it names, the composer offers the attachment only when
// one can go, the words come in every language, and every intent has its
// palette entry.

use systemprompt_ui_views::business::{
    AttachmentChip, ConversationRow, MessageLine, MessagesHost, MessagesIntent, MessagesModel,
    ThreadView, messages_bindings_in, messages_page,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Place;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::{Reach, RowRef};

use crate::views_support::{BRAND, REGULAR, find, has, run, settle, tokens};

struct App {
    model: MessagesModel,
    text: TextEdit,
    intents: Vec<MessagesIntent>,
}

fn send(app: &mut App, intent: MessagesIntent) {
    app.intents.push(intent);
}

const fn draft(app: &mut App) -> &mut TextEdit {
    &mut app.text
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = MessagesHost { send, draft };
    messages_page(
        tokens(BRAND, false),
        &app.model,
        &app.text,
        host,
        SizeClass::Regular,
    )
}

fn app(model: MessagesModel) -> Runtime<App> {
    run(
        App {
            model,
            text: TextEdit::default(),
            intents: Vec::new(),
        },
        view,
        REGULAR,
        false,
    )
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn list(unread: u32) -> MessagesModel {
    MessagesModel {
        place: Place::Pane,
        load: PageLoad::Ready,
        unread,
        conversations: vec![ConversationRow {
            id: RowRef("k1".to_owned()),
            title: "#sales".to_owned(),
            unread,
            selected: false,
        }],
        ..MessagesModel::default()
    }
}

fn thread(can_attach: bool, load: PageLoad) -> MessagesModel {
    let mut model = list(0);
    model.thread = Some(ThreadView {
        title: "#sales".to_owned(),
        load,
        messages: vec![MessageLine {
            id: RowRef("m1".to_owned()),
            author: "u1".to_owned(),
            mine: false,
            body: "hello".to_owned(),
            when: "2026-12-03 09:00".to_owned(),
            edited: true,
            deleted: false,
            attachments: vec!["Plan".to_owned()],
        }],
        attachments: vec![AttachmentChip {
            id: RowRef("d1".to_owned()),
            name: "Plan".to_owned(),
        }],
        can_attach,
        ..ThreadView::default()
    });
    model
}

#[test]
fn the_list_hands_the_host_open_and_refresh() {
    let mut rt = app(list(2));
    assert!(has(&rt, "conversation-unread-k1"));
    click(&mut rt, "conversation-k1");
    click(&mut rt, "messages-refresh");
    assert_eq!(
        rt.state.intents,
        [
            MessagesIntent::Open(RowRef("k1".to_owned())),
            MessagesIntent::Refresh
        ]
    );
}

#[test]
fn the_thread_hands_the_host_each_of_its_presses() {
    let mut rt = app(thread(true, PageLoad::Ready));
    assert!(has(&rt, "message-m1"));
    for key in [
        "message-attach-open",
        "message-attach-d1",
        "message-send",
        "thread-back",
    ] {
        click(&mut rt, key);
    }
    assert_eq!(
        rt.state.intents,
        [
            MessagesIntent::AttachOpenDocument,
            MessagesIntent::RemoveAttachment(RowRef("d1".to_owned())),
            MessagesIntent::Send,
            MessagesIntent::CloseThread,
        ]
    );
}

#[test]
fn the_attachment_step_waits_for_an_open_document() {
    let rt = app(thread(false, PageLoad::Ready));
    assert!(!has(&rt, "message-attach-open"));
}

#[test]
fn a_failed_thread_read_offers_a_retry() {
    let failed = PageLoad::Failed {
        cause: "no answer".to_owned(),
    };
    let mut rt = app(thread(false, failed));
    click(&mut rt, "thread-read-retry");
    assert_eq!(rt.state.intents, [MessagesIntent::Retry]);
}

#[test]
fn a_failed_send_says_why_in_place() {
    let mut model = thread(true, PageLoad::Ready);
    if let Some(open) = model.thread.as_mut() {
        open.failed = Some("not allowed".to_owned());
    }
    let rt = app(model);
    assert!(
        find(&rt, "thread-failed")
            .label
            .is_some_and(|l| l.contains("not allowed"))
    );
}

#[test]
fn the_conversations_speak_each_language() {
    let want = [
        (Locale::En, "No conversations yet."),
        (Locale::Es, "Aún no hay conversaciones."),
        (Locale::Fr, "Aucune conversation pour l'instant."),
        (Locale::Nl, "Nog geen gesprekken."),
    ];
    for (locale, empty) in want {
        let model = MessagesModel {
            locale,
            load: PageLoad::Ready,
            ..MessagesModel::default()
        };
        let rt = app(model);
        assert_eq!(
            find(&rt, "conversations-empty").label.as_deref(),
            Some(empty)
        );
    }
}

#[test]
fn every_intent_has_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let bindings = messages_bindings_in(locale);
        let row = Some(RowRef("k1".to_owned()));
        let made: Vec<MessagesIntent> = bindings
            .iter()
            .inspect(|b| assert!(matches!(b.reach, Reach::Palette(title) if !title.is_empty())))
            .filter_map(|b| b.intent(row.clone()))
            .collect();
        assert_eq!(made.len(), 7);
        assert!(made.contains(&MessagesIntent::Open(RowRef("k1".to_owned()))));
        assert!(made.contains(&MessagesIntent::RemoveAttachment(RowRef("k1".to_owned()))));
    }
}
