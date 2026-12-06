//! A finished Cloud run opened as its chat in this window.
//!
//! The run viewer's Open chat names the run's chat thread (its session ref,
//! the thread the farm bound to the run). [`CloudChatDesk`] reads the
//! thread's messages and replays its log, so a reply still in flight is
//! followed; a follow-up goes out as a prompt with an id minted here, so a
//! retry after a drop is not sent twice; Withdraw interrupts the turn that
//! waits. Events already heard are dropped by id, so a reconnect that
//! replays the log adds no line twice. With no instance applied the chat
//! waits a few times for Cloud to get ready, then says it is not available.

mod desk;
mod lookups;

use std::sync::Arc;

use systemprompt_device_members::routines::chats::{ChatThreadId, ChatsApi, CloudChats};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, KeyEvent, TextEdit};
use systemprompt_ui_views::frame::{SizeClass, page_key as table_key};
use systemprompt_ui_views::scheduled::cloud_chat::{
    CloudChatHost, CloudChatIntent, cloud_chat, cloud_chat_bindings_in,
};

use super::super::runner::ServiceLink;
use super::super::{Effect, Event, LiveApp};
use super::desks::{DesksEffect, DesksEvent};

pub use desk::{ChatEffect, ChatEvent, CloudChatDesk, PAUSE, TRIES};
pub use lookups::{
    BUDGET, CloudConversation, Lookup, get, is_running, list, route_missing, running,
};

// Why: one call of the chats API; a follow over it reads the log back once
// and ends, so the desk asks again while the reply is in flight.
// Why: each call answers within the budget; one that does not reads as Late
// so the page offers Retry instead of waiting out the transport.
pub async fn carry(api: &dyn ChatsApi, effect: ChatEffect) -> Option<ChatEvent> {
    tokio::time::timeout(BUDGET, carry_unbounded(api, effect))
        .await
        .unwrap_or(Some(ChatEvent::Late))
}

async fn carry_unbounded(api: &dyn ChatsApi, effect: ChatEffect) -> Option<ChatEvent> {
    Some(match effect {
        ChatEffect::Load(id) => {
            let read = async {
                let page = api.messages(&id, None, None).await?;
                Ok((page.messages, api.replay(&id, 0).await?))
            };
            ChatEvent::Loaded(read.await.map_err(Arc::new))
        },
        ChatEffect::Prompt(id, prompt) => ChatEvent::Accepted(
            api.prompt(&id, &prompt)
                .await
                .map(|accepted| accepted.assistant_message_id)
                .map_err(Arc::new),
        ),
        ChatEffect::Follow(id, after) => {
            ChatEvent::Heard(api.replay(&id, after).await.map_err(Arc::new), true)
        },
        ChatEffect::Interrupt(id) => {
            ChatEvent::Withdrawn(api.interrupt(&id).await.map_err(Arc::new))
        },
        ChatEffect::Wake(_) => return None,
    })
}

fn post(link: &'static ServiceLink, event: ChatEvent) {
    link.post(Event::Desks(DesksEvent::Chat(event)));
}

async fn follow(link: &'static ServiceLink, chats: &CloudChats, id: &ChatThreadId, after: i64) {
    let mut stream = match chats.follow(id, after).await {
        Ok(stream) => stream,
        Err(error) => return post(link, ChatEvent::Heard(Err(Arc::new(error)), true)),
    };
    while let Some(next) = stream.next().await {
        match next {
            Ok(event) => post(link, ChatEvent::Heard(Ok(vec![event]), false)),
            Err(error) => return post(link, ChatEvent::Heard(Err(Arc::new(error)), true)),
        }
    }
    post(link, ChatEvent::Heard(Ok(Vec::new()), true));
}

pub fn run(link: &'static ServiceLink, effect: ChatEffect) {
    if let ChatEffect::Wake(after) = effect {
        link.runtime.spawn(async move {
            tokio::time::sleep(after).await;
            post(link, ChatEvent::Due);
        });
        return;
    }
    let Ok(chats) = link.services.routines.chats() else {
        return post(link, ChatEvent::Unready);
    };
    link.runtime.spawn(async move {
        match effect {
            ChatEffect::Follow(id, after) => follow(link, &chats, &id, after).await,
            effect => {
                if let Some(event) = carry(&chats, effect).await {
                    post(link, event);
                }
            },
        }
    });
}

pub fn opened(link: &'static ServiceLink, chat: &str) {
    post(link, ChatEvent::Open(ChatThreadId::new(chat)));
}

fn push(app: &mut LiveApp, effects: Vec<ChatEffect>) {
    for effect in effects {
        app.push(Effect::Desks(DesksEffect::Chat(effect)));
    }
}

pub fn on_event(app: &mut LiveApp, event: ChatEvent) {
    let out = app.desks.chat.on_event(event);
    push(app, out);
}

pub fn intent(app: &mut LiveApp, intent: CloudChatIntent) {
    super::super::intents::pressed("cloud-chat", &intent);
    let out = app.desks.chat.on_intent(intent);
    push(app, out);
}

// Why: the chat shows over the run whose thread it is; another run opened
// in the viewer shows that run instead.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    let runs = &app.desks.runs;
    let shown = runs.open.as_ref().and_then(|id| runs.tasks.get(id));
    let bound = shown.and_then(|task| task.session_ref.as_deref());
    app.desks
        .chat
        .thread
        .as_ref()
        .is_some_and(|thread| bound == Some(thread.as_str()))
}

const fn draft(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.chat.draft
}

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let host = CloudChatHost {
        draft: &app.desks.chat.draft,
        draft_lens: draft,
        send: intent,
    };
    cloud_chat(t, &app.desks.chat.model, &host, size)
}

pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    table_key(app, ev, &cloud_chat_bindings_in(app.locale), intent)
}
