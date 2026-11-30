//! The chat between the shared library and the phone shell: the agent
//! directory and the history watched (and read once) while the session
//! admits chat, the one conversation the shell asks for held and watched
//! under the generation it was asked with, and the Chat destination's asks
//! carried out on the library's runtime. What the person wrote and the
//! bytes of a file are never written to the log.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use systemprompt_mobile_app::core::{
    AgentDirectory, AgentDirectoryListener, AgentDirectorySnapshot, AgentName, Chat,
    ChatConversation, ChatHistory, ChatHistoryListener, ChatHistorySnapshot, ContextId,
    ConversationListener, ConversationSnapshot, FeatureWatch, MobileError, runtime,
};
use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_views::components::theme::rune::AppHandle;
use systemprompt_ui_views::phone::chat::ChatAsk;
use systemprompt_ui_views::phone::{PhoneShell, chat_flow};

/// The chat slice and its two watched surfaces, held while chat is
/// admitted.
struct Slice {
    handle: AppHandle<PhoneShell>,
    chat: Arc<Chat>,
    agents: Arc<AgentDirectory>,
    history: Arc<ChatHistory>,
    watches: Vec<Arc<FeatureWatch>>,
}

/// The conversation the shell holds, under the generation it asked with.
struct Held {
    generation: u64,
    conversation: Arc<ChatConversation>,
    watch: Option<Arc<FeatureWatch>>,
}

static SLICE: Mutex<Option<Slice>> = Mutex::new(None);
static HELD: Mutex<Option<Held>> = Mutex::new(None);

fn release() {
    let held = HELD.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(watch) = held.and_then(|h| h.watch) {
        watch.cancel();
    }
}

pub fn stop_chat() {
    release();
    let slice = SLICE.lock().unwrap_or_else(PoisonError::into_inner).take();
    for watch in slice.into_iter().flat_map(|s| s.watches) {
        watch.cancel();
    }
}

fn keep(watch: Arc<FeatureWatch>) {
    match SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_mut()
    {
        Some(slice) => slice.watches.push(watch),
        None => watch.cancel(),
    }
}

/// Watches the agents and the history while the session admits chat, and
/// reads each once; drops them, and the held conversation, when not.
pub fn follow_chat(handle: &AppHandle<PhoneShell>, admitted: bool) {
    if !admitted {
        stop_chat();
        return;
    }
    if SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some()
    {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let opened = app
        .chat()
        .and_then(|chat| Ok((chat.agents()?, chat.history()?, chat)));
    let (agents, history, chat) = match opened {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("systemprompt-ui: the chat could not be opened: {error}");
            return;
        },
    };
    *SLICE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Slice {
        handle: handle.clone(),
        chat,
        agents: Arc::clone(&agents),
        history: Arc::clone(&history),
        watches: Vec::new(),
    });
    let feed = Arc::new(Feed {
        handle: handle.clone(),
        generation: 0,
    });
    drop(rt.spawn(async move {
        match agents
            .watch(Arc::clone(&feed) as Arc<dyn AgentDirectoryListener>)
            .await
        {
            Ok(watch) => keep(watch),
            Err(error) => eprintln!("systemprompt-ui: the agents could not be watched: {error}"),
        }
        match history.watch(feed as Arc<dyn ChatHistoryListener>).await {
            Ok(watch) => keep(watch),
            Err(error) => eprintln!("systemprompt-ui: the history could not be watched: {error}"),
        }
        if let Err(error) = agents.refresh().await {
            eprintln!("systemprompt-ui: the agents could not be read: {error}");
        }
        if let Err(error) = history.refresh().await {
            eprintln!("systemprompt-ui: the history could not be read: {error}");
        }
    }));
}

struct Feed {
    handle: AppHandle<PhoneShell>,
    generation: u64,
}

impl AgentDirectoryListener for Feed {
    fn changed(&self, state: AgentDirectorySnapshot) {
        let now = SystemTime::now();
        self.handle.update(move |s: &mut PhoneShell, _| {
            s.chat.agents = Some(state);
            s.chat.agents_at = Some(now);
        });
    }
}

impl ChatHistoryListener for Feed {
    fn changed(&self, state: ChatHistorySnapshot) {
        let now = SystemTime::now();
        self.handle.update(move |s: &mut PhoneShell, _| {
            s.chat.history = Some(state);
            s.chat.history_at = Some(now);
        });
    }
}

impl ConversationListener for Feed {
    fn changed(&self, state: ConversationSnapshot) {
        let now = SystemTime::now();
        let generation = self.generation;
        self.handle
            .update(move |s: &mut PhoneShell, _| chat_flow::receive(s, generation, state, now));
    }
}

fn failed(handle: &AppHandle<PhoneShell>, generation: u64, error: MobileError) {
    handle.update(move |s: &mut PhoneShell, _| chat_flow::open_failed(s, generation, &error));
}

// Why: a conversation is held, then watched; a watch that arrives after
// the person left it is cancelled rather than kept.
fn hold(handle: &AppHandle<PhoneShell>, generation: u64, conversation: Arc<ChatConversation>) {
    *HELD.lock().unwrap_or_else(PoisonError::into_inner) = Some(Held {
        generation,
        conversation: Arc::clone(&conversation),
        watch: None,
    });
    let Ok(rt) = runtime::runtime() else {
        return;
    };
    let feed = Arc::new(Feed {
        handle: handle.clone(),
        generation,
    });
    drop(rt.spawn(async move {
        match conversation.watch(feed).await {
            Ok(watch) => match HELD.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
                Some(held) if held.generation == generation => held.watch = Some(watch),
                _ => watch.cancel(),
            },
            Err(error) => {
                eprintln!("systemprompt-ui: the conversation could not be watched: {error}")
            },
        }
    }));
}

fn conversation() -> Option<Arc<ChatConversation>> {
    HELD.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|held| Arc::clone(&held.conversation))
}

/// Carries out one of the Chat destination's asks on the library's chat.
pub fn call_chat(ask: ChatAsk) {
    let slice = SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|s| {
            (
                s.handle.clone(),
                Arc::clone(&s.chat),
                Arc::clone(&s.agents),
                Arc::clone(&s.history),
            )
        });
    let (Some((handle, chat, agents, history)), Ok(rt)) = (slice, runtime::runtime()) else {
        eprintln!("systemprompt-ui: no chat for {ask:?}");
        return;
    };
    match ask {
        ChatAsk::Release => release(),
        ChatAsk::Start { agent, generation } => {
            release();
            let started = match AgentName::try_new(agent) {
                Ok(name) => chat.start(name),
                Err(error) => {
                    eprintln!(
                        "systemprompt-ui: the agent is not a name the instance takes: {error}"
                    );
                    Err(MobileError::NotFound)
                },
            };
            match started {
                Ok(conversation) => hold(&handle, generation, conversation),
                Err(error) => failed(&handle, generation, error),
            }
        },
        ChatAsk::Open {
            context,
            generation,
        } => {
            release();
            let Ok(id) = ContextId::try_new(context) else {
                failed(&handle, generation, MobileError::NotFound);
                return;
            };
            drop(rt.spawn(async move {
                match chat.open(id).await {
                    Ok(conversation) => hold(&handle, generation, conversation),
                    Err(error) => failed(&handle, generation, error),
                }
            }));
        },
        ChatAsk::RefreshAgents => run("read the agents", async move { agents.refresh().await }),
        ChatAsk::RefreshHistory => run("read the history", async move { history.refresh().await }),
        ChatAsk::NextHistory => run(
            "read more history",
            async move { history.next_page().await },
        ),
        other => converse(other),
    }
}

fn run(what: &'static str, call: impl Future<Output = Result<(), MobileError>> + Send + 'static) {
    let Ok(rt) = runtime::runtime() else {
        return;
    };
    drop(rt.spawn(async move {
        if let Err(error) = call.await {
            eprintln!("systemprompt-ui: the chat could not {what}: {error}");
        }
    }));
}

// Why: a send sets the library's composer to the draft when they differ.
fn converse(ask: ChatAsk) {
    let Some(held) = conversation() else {
        eprintln!("systemprompt-ui: no conversation for {ask:?}");
        return;
    };
    run("carry out an ask", async move {
        match ask {
            ChatAsk::Send { text } => {
                if held.state().composer.text != text {
                    held.edit(text).await?;
                }
                held.send().await
            },
            ChatAsk::Dictated { words } => held.dictated(words).await,
            ChatAsk::Attach { name, mime, bytes } => held.attach(name, mime, bytes).await,
            ChatAsk::Detach { index } => held.detach(index).await,
            ChatAsk::Stop => held.stop().await,
            ChatAsk::Retry => held.retry().await,
            ChatAsk::Release
            | ChatAsk::Start { .. }
            | ChatAsk::Open { .. }
            | ChatAsk::RefreshAgents
            | ChatAsk::RefreshHistory
            | ChatAsk::NextHistory => Ok(()),
        }
    });
}
