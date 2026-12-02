//! Chat: one ordered transcript on the plain ground, my lines as trailing
//! bubbles, the agent's prose as markdown, tool activity folded into one
//! disclosure row, and held calls inline (Allow there resumes the reply, no
//! navigation), with the composer docked above the keyboard. Stop replaces
//! Send while a reply streams, a failed send keeps the draft, and the mic
//! sits in send's place while the draft is empty. Without an open
//! conversation the screen lists the agents to start one with.

mod dictate;
mod history;
mod lines;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::composer::{Composer, ComposerActions, SendState};
use systemprompt_ui_components::grouped::GroupedRow;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{
    El, Haptic, LiveRegion, TextStyle, Tx, col, row, text,
};

use super::Ctx;
use super::states::{Empty, carded, page};
use crate::clock::absolute;
use crate::model::{HeldCard, ListPhase};
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

pub(super) const COMPOSER_KEY: &str = "composer";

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
    let placeholder = if s.listening {
        "Listening"
    } else {
        "Ask anything"
    };
    let mut props = Composer::new(COMPOSER_KEY, "Message")
        .placeholder(placeholder)
        .state(state);
    if let Some(agent) = agent.filter(|a| !a.is_empty()) {
        props = props.agent(agent);
    }
    if dictate::shown(s.listening, state) {
        props = props.trailing(dictate::mic(c, s.listening));
    }
    let capsule = props.view(
        c.t,
        &s.composer,
        |s: &mut PhoneState| &mut s.composer,
        ComposerActions {
            agent: |s: &mut PhoneState, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                s.new_chat();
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

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn held(c: &Ctx<'_>, s: &PhoneState, card: &HeldCard) -> El {
    let t = c.t;
    let p = &t.phone;
    let sp = &t.layout.space;
    let strong = TextStyle {
        weight: t.headings.title.weight,
        ..t.kit.ty.body
    };
    let mut el = col()
        .key(format!("held-{}", card.id))
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(p.grouped_card)
        .border(t.layout.hairline, p.hairline)
        .radius(t.kit.radius.md)
        .role("group")
        .label(format!(
            "{} is waiting for a decision: {}. Expires {}.",
            card.tool,
            card.summary,
            absolute(card.expires_at)
        ))
        .child(
            row()
                .key("held-head")
                .w_full()
                .gap(sp.xs)
                .center_y()
                .a11y_hidden()
                .child(text(card.tool.clone()).font(strong).color(p.text_strong))
                .child(
                    text(s.chat.agent.clone())
                        .font(t.kit.ty.text_small)
                        .color(p.text_tertiary)
                        .truncate()
                        .shrink(),
                ),
        )
        .child(
            text(card.summary.clone())
                .key("held-summary")
                .font(t.kit.ty.mono)
                .color(p.text_secondary)
                .wrap()
                .a11y_hidden(),
        );
    if s.admitted.approvals {
        let allow = card.id.clone();
        let deny = card.id.clone();
        el = el.child(
            row()
                .key("held-actions")
                .w_full()
                .gap(sp.xs)
                .child(
                    super::touch(
                        ButtonProps::new(format!("held-allow-{}", card.id), "Allow")
                            .size(super::control(c.size))
                            .kind(ButtonKind::Primary)
                            .view(t, move |s: &mut PhoneState| s.decide(allow.clone(), true)),
                        c,
                    )
                    .grow(1.0),
                )
                .child(
                    super::touch(
                        ButtonProps::new(format!("held-deny-{}", card.id), "Deny")
                            .size(super::control(c.size))
                            .kind(ButtonKind::Secondary)
                            .view(t, move |s: &mut PhoneState| s.decide(deny.clone(), false)),
                        c,
                    )
                    .grow(1.0),
                ),
        );
    }
    el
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
    page(c, s, "agents", "Agents", children)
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
        .children(model.held.iter().map(|card| held(c, s, card)));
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
