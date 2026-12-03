//! Chat: one ordered transcript on the plain ground, my lines as trailing
//! bubbles, the agent's prose as markdown, tool activity folded into one
//! disclosure row, and held calls inline (Allow there resumes the reply, no
//! navigation), with the composer docked above the keyboard. Stop replaces
//! Send while a reply streams, a failed send keeps the draft, and the mic
//! sits in send's place while the draft is empty. Without an open
//! conversation the screen lists the agents to start one with. The same
//! composer is home's, where it starts a conversation or says why it cannot.

mod dictate;
mod held;
mod history;
mod lines;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::composer::{Composer, ComposerActions, SendState};
use systemprompt_ui_components::grouped::GroupedRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, Haptic, LiveRegion, Tx, col};
use systemprompt_ui_components::typography::body;

use super::Ctx;
use super::chrome::NEW_CHAT_FLIGHT;
use super::states::{Empty, carded, scroll_page};
use super::words::ShellWords as W;
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

pub(super) const COMPOSER_KEY: &str = "composer";

// Why: why home cannot start a chat now, when it cannot.
const fn unavailable(s: &PhoneState) -> Option<W> {
    if !s.admitted.chat {
        Some(W::ChatNotOffered)
    } else if s.chat.agents.is_empty() {
        Some(W::NoAgent)
    } else {
        None
    }
}

pub(super) fn composer(c: &Ctx<'_>, s: &PhoneState, home: bool) -> El {
    let sp = &c.t.layout.space;
    let chat = &s.chat;
    let state = if home {
        SendState::of(&s.composer.text, false, false, false)
    } else {
        SendState::of(
            &s.composer.text,
            chat.sending,
            chat.streaming,
            chat.stopping,
        )
    };
    // Why: the chip opens the agent picker. An open conversation keeps its
    // agent (the title names it), so there the chip would only abandon the
    // conversation under a "Change agent" label; it is absent instead.
    let agent = if home {
        chat.agents.first().cloned()
    } else {
        None
    };
    let placeholder = if s.listening { W::Listening } else { W::Ask };
    let mut props = Composer::new(COMPOSER_KEY, W::Message.text(s.locale))
        .placeholder(placeholder.text(s.locale))
        .state(state);
    if let Some(agent) = agent.filter(|a| !a.is_empty()) {
        props = props.agent(agent);
    }
    // Why: home's composer is always there. Where it cannot start a chat it
    // says why; while home is the page on top its agent is one end of the
    // flight to the header of the conversation a send opens.
    if let Some(reason) = unavailable(s).filter(|_| home) {
        props = props.unavailable(reason.text(s.locale));
    } else if dictate::shown(s.listening, state) {
        props = props.trailing(dictate::mic(c, s.listening));
    }
    if home && *s.routes.top() == Screen::Home {
        props = props.connect("row", NEW_CHAT_FLIGHT);
    }
    let capsule = props.view(
        c.t,
        &s.composer,
        |s: &mut PhoneState| &mut s.composer,
        ComposerActions {
            agent: |s: &mut PhoneState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                s.pick_agent();
            },
            send: move |s: &mut PhoneState| {
                if home {
                    s.home_send();
                } else {
                    s.chat_send();
                }
            },
            stop: |s: &mut PhoneState| s.send(Intent::ChatStop),
        },
    );
    let dock = col()
        .key("composer-dock")
        .w_full()
        .px(if c.size.is_compact() { sp.md } else { sp.xl })
        .pt(sp.xs)
        .pb(sp.xs)
        .fill(c.t.phone.canvas)
        .child(capsule);
    super::keyboard_lift(dock, c)
}

fn agents(c: &Ctx<'_>, s: &PhoneState) -> El {
    let rows = s
        .chat
        .agents
        .iter()
        .map(|agent| {
            let name = agent.clone();
            GroupedRow::new(format!("agent-{agent}"), agent.clone())
                .leading(Avatar::new(agent.clone(), agent.clone()).build(c.t))
                .chevron()
                .on_press(move |s: &mut PhoneState| s.start_chat(name.clone()))
                .build(c.t)
        })
        .collect::<Vec<_>>();
    let phase = if rows.is_empty() {
        ListPhase::Empty
    } else {
        ListPhase::Content
    };
    let empty = Empty {
        what: "agents",
        title: "No agent is available.",
        next: "Agents the instance offers you appear here.",
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut children = carded(c, &phase, rows, &empty, &Screen::Chat);
    children.extend(history::past(c, s));
    scroll_page(c, s, "agents", "Agents", children)
}

// Why: an open conversation with nothing said yet: the agent it is with,
// so the page is never blank while its first message is on its way.
fn empty(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let agent = s.chat.agent.clone();
    col()
        .key("chat-empty")
        .w_full()
        .items_center()
        .gap(t.layout.space.sm)
        .py(t.layout.space.xl)
        .label(agent.clone())
        .child(Avatar::new(agent.clone(), agent.clone()).build(t))
        .child(
            body(t, c.size, agent)
                .color(t.phone.text_tertiary)
                .a11y_hidden(),
        )
}

pub(super) fn chat(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.chat;
    if !model.open {
        return agents(c, s);
    }
    let sp = &c.t.layout.space;
    let mut transcript = col()
        .key("transcript-rows")
        .w_full()
        .px(if c.size.is_compact() { sp.md } else { sp.xl })
        .pt(sp.sm)
        .pb(sp.md)
        .gap(sp.md)
        .live_region(LiveRegion::Polite)
        .children(lines::transcript(c, s))
        .children(model.held.iter().map(|card| held::held(c, s, card)));
    if model.lines.is_empty() && model.held.is_empty() {
        transcript = transcript.child(empty(c, s));
    }
    if let Some(why) = &model.fault {
        transcript = transcript.child(
            Callout::new(
                "chat-fault",
                CalloutTone::Danger,
                "That did not go through",
                why.clone(),
            )
            .next_step("Your message is still in the box below.")
            .size_class(c.size)
            .action("Try again", |s: &mut PhoneState| s.send(Intent::ChatRetry))
            .build(c.t),
        );
    }
    if let Some(why) = &model.ended {
        transcript = transcript.child(
            Callout::new(
                "chat-ended",
                CalloutTone::Danger,
                "The session stopped",
                why.clone(),
            )
            .next_step("Start a new chat to try again.")
            .size_class(c.size)
            .action("New chat", |s: &mut PhoneState| s.new_chat())
            .build(c.t),
        );
    }
    col()
        .key("chat")
        .w_full()
        .h_full()
        .fill(c.t.phone.canvas)
        .child(
            col()
                .key("transcript-box")
                .w_full()
                .grow(1.0)
                .min_h(sp.none)
                .child(super::scrolled_under(
                    ScrollArea::new("transcript")
                        .label("Conversation")
                        .follow_end()
                        .child(transcript)
                        .build(c.t),
                    s,
                )),
        )
        .child(composer(c, s, false))
}
