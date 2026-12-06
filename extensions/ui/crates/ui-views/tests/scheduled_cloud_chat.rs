// The cloud chat at every size, brand and scheme: progress notes drawn as
// quiet lines, the reply streaming with Withdraw, the follow-up sent once
// written, the reason in words when Cloud is not there with Try again, the
// notes split from a reply's text, and every intent in the palette.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::cloud_chat::{
    CLOUD_CHAT_KEY, CloudChatHost, CloudChatIntent, CloudChatLine, CloudChatLineKind,
    CloudChatModel, CloudChatPhase, CloudUnavailable, cloud_chat, cloud_chat_bindings_in, notes_of,
};

use crate::views_support::{
    BRAND, REGULAR, assert_labelled, assert_still, has, matrix, run, sizes, tokens,
};

struct ChatApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    model: CloudChatModel,
    draft: TextEdit,
    sent: Vec<CloudChatIntent>,
}

fn send(app: &mut ChatApp, intent: CloudChatIntent) {
    app.sent.push(intent);
}

fn draft(app: &mut ChatApp) -> &mut TextEdit {
    &mut app.draft
}

fn view(app: &ChatApp, _: &mut Cx<ChatApp>) -> El {
    let host = CloudChatHost {
        draft: &app.draft,
        draft_lens: draft,
        send,
    };
    cloud_chat(tokens(app.brand, app.dark), &app.model, &host, app.size)
}

fn line(key: &str, kind: CloudChatLineKind, text: &str) -> CloudChatLine {
    CloudChatLine {
        key: key.to_owned(),
        kind,
        text: text.to_owned(),
    }
}

fn model(phase: CloudChatPhase) -> CloudChatModel {
    CloudChatModel {
        phase,
        lines: vec![
            line("m1", CloudChatLineKind::Person, "Triage the issues"),
            line("m2", CloudChatLineKind::Note, "Reading repository"),
            line("m3", CloudChatLineKind::Reply, "Three issues triaged."),
        ],
        ..CloudChatModel::default()
    }
}

fn app(phase: CloudChatPhase) -> ChatApp {
    ChatApp {
        brand: BRAND,
        dark: false,
        size: SizeClass::Regular,
        model: model(phase),
        draft: TextEdit::default(),
        sent: Vec::new(),
    }
}

fn tap<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn phases() -> Vec<CloudChatPhase> {
    vec![
        CloudChatPhase::Loading,
        CloudChatPhase::Ready,
        CloudChatPhase::Replying,
        CloudChatPhase::Waiting { attempt: 2 },
        CloudChatPhase::Unavailable(CloudUnavailable::Unpaid),
        CloudChatPhase::Stranded,
        CloudChatPhase::Gone,
    ]
}

#[test]
fn scheduled_cloud_chat_draws_every_phase_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for phase in phases() {
                let chat = ChatApp {
                    brand,
                    dark,
                    size,
                    ..app(phase)
                };
                let rt = run(chat, view, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, CLOUD_CHAT_KEY));
                match phase {
                    CloudChatPhase::Loading => assert!(has(&rt, "cloud-chat-loading")),
                    CloudChatPhase::Ready => assert!(has(&rt, "cloud-chat-line-m2-text")),
                    CloudChatPhase::Replying => assert!(has(&rt, "cloud-chat-withdraw")),
                    CloudChatPhase::Unavailable(_) | CloudChatPhase::Stranded => {
                        assert!(has(&rt, "cloud-chat-retry"));
                    },
                    CloudChatPhase::Waiting { .. } | CloudChatPhase::Gone => {
                        assert!(has(&rt, "cloud-chat-reason") && !has(&rt, "cloud-chat-retry"));
                    },
                }
            }
        }
    }
}

#[test]
fn scheduled_cloud_chat_a_progress_note_is_a_quiet_line_with_no_speaker() {
    let rt = run(app(CloudChatPhase::Ready), view, REGULAR, false);
    assert!(has(&rt, "cloud-chat-line-m1-who"));
    assert!(has(&rt, "cloud-chat-line-m3-who"));
    assert!(
        !has(&rt, "cloud-chat-line-m2-who"),
        "a note names no speaker"
    );
}

#[test]
fn scheduled_cloud_chat_withdraw_goes_while_cloud_works() {
    let mut chat = app(CloudChatPhase::Replying);
    chat.model.note = Some("Running tests".to_owned());
    let mut rt = run(chat, view, REGULAR, false);
    assert!(has(&rt, "cloud-chat-note"));
    tap(&mut rt, "cloud-chat-withdraw");
    rt.update(|app, _| assert_eq!(app.sent, vec![CloudChatIntent::Withdraw]));
}

#[test]
fn scheduled_cloud_chat_a_follow_up_is_sent_once_written() {
    let mut rt = run(app(CloudChatPhase::Ready), view, REGULAR, false);
    tap(&mut rt, "cloud-chat-send");
    rt.update(|app, _| assert!(app.sent.is_empty(), "an empty follow-up is not sent"));
    rt.update(|app, _| app.draft = TextEdit::new("Now open a pull request"));
    rt.frame(0.0);
    tap(&mut rt, "cloud-chat-send");
    rt.update(|app, _| assert_eq!(app.sent, vec![CloudChatIntent::Send]));
}

#[test]
fn scheduled_cloud_chat_each_refusal_reads_in_its_own_words() {
    let reasons = [
        CloudUnavailable::Refused,
        CloudUnavailable::Unpaid,
        CloudUnavailable::Revoked,
        CloudUnavailable::Unreachable,
        CloudUnavailable::Withheld,
    ];
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let mut said = Vec::new();
        for why in reasons {
            let mut chat = app(CloudChatPhase::Unavailable(why));
            chat.model.locale = locale;
            let rt = run(chat, view, REGULAR, false);
            let text = rt
                .elements()
                .into_iter()
                .filter(|e| {
                    e.key
                        .as_deref()
                        .is_some_and(|k| k.starts_with("cloud-chat-reason"))
                })
                .filter_map(|e| e.label.clone().or_else(|| e.text.clone()))
                .collect::<String>();
            said.push(text);
        }
        said.sort();
        said.dedup();
        assert_eq!(
            said.len(),
            reasons.len(),
            "{locale:?}: each refusal is worded"
        );
    }
}

#[test]
fn scheduled_cloud_chat_notes_split_from_a_reply() {
    let split = notes_of(
        "**Reading repository**\n\nFound three.\n\nAll **bold** here\n\n**Running tests**",
        CloudChatLineKind::Reply,
    );
    let kinds: Vec<CloudChatLineKind> = split.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        vec![
            CloudChatLineKind::Note,
            CloudChatLineKind::Reply,
            CloudChatLineKind::Note
        ]
    );
    assert_eq!(split[1].1, "Found three.\n\nAll **bold** here");
}

#[test]
fn scheduled_cloud_chat_every_intent_is_in_the_palette() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(cloud_chat_bindings_in(locale).len(), 4);
    }
}
