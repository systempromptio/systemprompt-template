//! Chat on the phone: the Conversation section's transcript and composer drawn
//! by the shared views at the phone's size class, each press sent to the
//! section through the phone's port.
//!
//! The composer is docked above the keyboard, with the mic in Send's place
//! while the draft is empty; the same composer is home's, where a send starts a
//! conversation or the capsule says why it cannot. What the section opens over
//! the page (a session's menu, the rename field, the agent picker, a message's
//! menu) is a bottom sheet ([`sheets`]). With nothing open the page lists the
//! agents and the past conversations.

mod agents;
mod dictate;
mod sheets;

use systemprompt_identifiers::CallId;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, ScrollPos, col, row};
use systemprompt_ui_sections::approvals::ApprovalsIntent;
use systemprompt_ui_sections::conversation::ConversationIntent;
use systemprompt_ui_sections::conversation::model::SessionRow;
use systemprompt_ui_views::conversation::{
    self, ComposerSlots, ConversationHost, TranscriptLook, transcript_page,
};

pub(super) use sheets::sheets;

use super::Ctx;
use super::chrome::NEW_CHAT_FLIGHT;
use super::words::ShellWords as W;
use crate::route::Screen;
use crate::state::PhoneState;

pub(super) fn send(s: &mut PhoneState, intent: ConversationIntent) {
    s.conversation_intent(intent);
}

// Why: a call the transcript holds is decided through the Approvals
// section when its queue lists it, and sent as it is when it does not yet
// (`PhoneState::decide`).
fn decide(s: &mut PhoneState, intent: ApprovalsIntent) {
    match intent {
        ApprovalsIntent::Allow(call) => s.decide(CallId::new(call.0), true),
        ApprovalsIntent::Deny(call) => s.decide(CallId::new(call.0), false),
        other => s.approvals_intent(other),
    }
}

fn link(s: &mut PhoneState, url: &str) {
    s.platform().open_url(url);
}

const HOST: ConversationHost<PhoneState> = ConversationHost { send, decide };

// Why: the row of the page on top, which the drawer marks as selected.
pub(super) fn is_current(s: &PhoneState, row: &SessionRow) -> bool {
    match s.routes.top() {
        Screen::Run(id) => id.as_str() == row.id.as_str(),
        Screen::Chat => s.conversation.is_open(&row.id),
        _ => false,
    }
}

// Why: why home cannot start a chat now, when it cannot.
const fn unavailable(s: &PhoneState) -> Option<W> {
    if !s.admitted.chat {
        Some(W::ChatNotOffered)
    } else if s.conversation.agents.is_empty() {
        Some(W::NoAgent)
    } else {
        None
    }
}

pub(super) fn composer(c: &Ctx<'_>, s: &PhoneState, home: bool) -> El {
    let sp = &c.t.layout.space;
    let mut slots = ComposerSlots::default();
    if s.listening {
        slots.placeholder = Some(W::Listening.text(s.locale).to_owned());
    }
    // Why: home's composer is always there. Where it cannot start a chat it
    // says why; while home is the page on top its agent is one end of the
    // flight to the header of the conversation a send opens.
    if let Some(reason) = unavailable(s).filter(|_| home) {
        slots.unavailable = Some(reason.text(s.locale).to_owned());
    } else if dictate::shown(s.listening, conversation::send_state(&s.conversation)) {
        slots.trailing = Some(dictate::mic(c, s.listening));
    }
    if home && *s.routes.top() == Screen::Home {
        slots.flight = Some(("row".to_owned(), NEW_CHAT_FLIGHT.to_owned()));
    }
    let capsule = conversation::composer(c.t, &s.conversation, send, slots);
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

pub(super) fn chat(c: &Ctx<'_>, s: &PhoneState) -> El {
    let Some(open) = s.conversation.open.as_ref() else {
        return agents::page(c, s);
    };
    let look = TranscriptLook {
        size: c.size,
        width: s.viewport.0,
        reduced: c.reduced,
        decides: s.admitted.approvals,
        link,
        artifact: Some(super::artifact::inline_draw(s)),
    };
    // Why: the header draws its hairline while content is under it, and the
    // section hears when the reader is more than a row from the newest line.
    let scrolled = s.scrolled.clone();
    let away = s.away.clone();
    let slack = c.t.layout.row_tall;
    let on_scroll = move |at: ScrollPos| {
        scrolled.set(if at.offset[1] > 0.0 { 1.0 } else { 0.0 });
        away.set(if at.max[1] - at.offset[1] > slack {
            1.0
        } else {
            0.0
        });
    };
    col()
        .key("chat")
        .w_full()
        .h_full()
        .fill(c.t.phone.canvas)
        .children(super::artifact::count(c, s).map(|count| {
            row()
                .key("chat-artifacts")
                .w_full()
                .px(c.t.layout.space.md)
                .justify_end()
                .child(count)
        }))
        .child(transcript_page(
            c.t,
            &s.conversation,
            open,
            (HOST, &look),
            on_scroll,
        ))
        .child(composer(c, s, false))
}
