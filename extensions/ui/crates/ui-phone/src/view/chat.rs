//! Home and chat. Home is the empty conversation: a greeting, the composer
//! and a chip per admitted destination with its count. Chat is one ordered
//! transcript with the held calls inline (Allow there resumes the reply, no
//! navigation) and the composer docked above the keyboard; Stop replaces
//! Send while a reply streams, and a failed send keeps the draft.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography::{body, item_title, mono};

use super::Ctx;
use super::states::{Empty, listed, page};
use crate::clock::absolute;
use crate::model::{ChatLine, HeldCard};
use crate::route::Screen;
use crate::state::PhoneState;

pub const COMPOSER_KEY: &str = "composer";

pub(super) fn composer(c: &Ctx<'_>, s: &PhoneState, home: bool) -> El {
    let sp = &c.t.layout.space;
    let field = TextFieldProps::new(COMPOSER_KEY, "Message")
        .placeholder("Ask anything")
        .view(c.t, &s.composer, |s: &mut PhoneState| &mut s.composer);
    let button = if !home && (s.chat.streaming || s.chat.stopping) {
        super::touch(
            ButtonProps::new("stop", "Stop")
                .size(super::control(c.size))
                .busy(s.chat.stopping)
                .view(c.t, |s: &mut PhoneState| {
                    s.send(crate::state::Intent::ChatStop)
                }),
            c,
        )
    } else if home {
        super::touch(
            ButtonProps::new("send", "Send")
                .size(super::control(c.size))
                .kind(ButtonKind::Primary)
                .view(c.t, PhoneState::home_send),
            c,
        )
    } else {
        super::touch(
            ButtonProps::new("send", "Send")
                .size(super::control(c.size))
                .kind(ButtonKind::Primary)
                .busy(s.chat.sending)
                .disabled(s.chat.sending)
                .view(c.t, PhoneState::chat_send),
            c,
        )
    };
    col()
        .key("composer-dock")
        .w_full()
        .px(if c.size.is_compact() { sp.md } else { sp.xl })
        .pt(sp.sm)
        .pb(c.insets.lift() + sp.sm)
        .gap(sp.xs)
        .child(field)
        .child(button)
}

fn line(c: &Ctx<'_>, index: usize, item: &ChatLine) -> El {
    let sp = &c.t.layout.space;
    match item {
        ChatLine::Me { text, at } => row()
            .key(format!("line-{index}"))
            .w_full()
            .justify_end()
            .label(format!("You, {}: {text}", absolute(*at)))
            .child(
                col()
                    .max_w(c.t.layout.row_tall * 7.0)
                    .padding(sp.sm)
                    .fill(c.t.kit.c.layer_01)
                    .child(body(c.t, c.size, text.clone()).wrap().a11y_hidden()),
            ),
        ChatLine::Agent { text, complete } => {
            let shown = if *complete || !text.is_empty() {
                text.clone()
            } else {
                "…".to_owned()
            };
            body(c.t, c.size, shown)
                .key(format!("line-{index}"))
                .wrap()
                .w_full()
                .busy(!complete)
        },
        ChatLine::Tool { name, finished } => {
            let words = if *finished {
                format!("Used {name}")
            } else {
                format!("Running {name}")
            };
            row()
                .key(format!("line-{index}"))
                .label(words.clone())
                .child(Chip::new("status", words).build(c.t))
        },
    }
}

fn held(c: &Ctx<'_>, s: &PhoneState, card: &HeldCard) -> El {
    let sp = &c.t.layout.space;
    let mut el = col()
        .key(format!("held-{}", card.id))
        .w_full()
        .padding(sp.sm)
        .gap(sp.xs)
        .fill(c.t.kit.c.layer_01)
        .role("group")
        .label(format!(
            "{} is waiting for a decision: {}. Expires {}.",
            card.tool,
            card.summary,
            absolute(card.expires_at)
        ))
        .child(item_title(c.t, c.size, card.tool.clone()))
        .child(mono(c.t, c.size, card.summary.clone()).wrap());
    if s.admitted.approvals {
        let allow = card.id.clone();
        let deny = card.id.clone();
        el = el.child(
            row()
                .gap(sp.xs)
                .child(super::touch(
                    ButtonProps::new(format!("held-allow-{}", card.id), "Allow")
                        .size(super::control(c.size))
                        .kind(ButtonKind::Primary)
                        .view(c.t, move |s: &mut PhoneState| s.decide(allow.clone(), true)),
                    c,
                ))
                .child(super::touch(
                    ButtonProps::new(format!("held-deny-{}", card.id), "Deny")
                        .size(super::control(c.size))
                        .kind(ButtonKind::Danger)
                        .view(c.t, move |s: &mut PhoneState| s.decide(deny.clone(), false)),
                    c,
                )),
        );
    }
    el
}

/// One conversation, or the agents to start one with.
pub fn chat(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.chat;
    if !model.open {
        let rows = model
            .agents
            .iter()
            .map(|agent| {
                let name = agent.clone();
                ListRow::new(format!("agent-{agent}"), agent.clone())
                    .on_press(move |s: &mut PhoneState| s.start_chat(name.clone()))
                    .build(c.t)
                    .role("button")
                    .min_h(c.size.hit_target(c.t))
            })
            .collect::<Vec<_>>();
        let phase = if rows.is_empty() {
            crate::model::ListPhase::Empty
        } else {
            crate::model::ListPhase::Content
        };
        let empty = Empty {
            what: "agents",
            title: "No agent is available",
            next: "Agents the instance offers you appear here.",
        };
        return page(
            c,
            "agents",
            "Agents",
            listed(c, &phase, rows, &empty, &Screen::Chat),
        );
    }
    let lines = model
        .lines
        .iter()
        .enumerate()
        .map(|(index, item)| line(c, index, item));
    let mut transcript = col()
        .key("transcript-rows")
        .w_full()
        .px(if c.size.is_compact() {
            c.t.layout.space.md
        } else {
            c.t.layout.space.xl
        })
        .gap(c.t.layout.space.sm)
        .live_region(LiveRegion::Polite)
        .children(lines)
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
            .action("Try again", |s: &mut PhoneState| {
                s.send(crate::state::Intent::ChatRetry)
            })
            .build(c.t),
        );
    }
    col()
        .key("chat")
        .w_full()
        .h_full()
        .child(
            col()
                .key("transcript-box")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(
                    ScrollArea::new("transcript")
                        .label("Conversation")
                        .follow_end()
                        .child(transcript)
                        .build(c.t),
                ),
        )
        .child(composer(c, s, false))
}
