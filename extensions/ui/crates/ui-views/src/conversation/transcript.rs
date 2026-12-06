//! The open conversation.
//!
//! Its lines in order with the calls it holds inline, what a failed send or an
//! ended session says with its next step, and a pill back to the newest line
//! while the reader is scrolled up.

use std::rc::Rc;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollPos, Tx, col, icon, row};
use systemprompt_ui_components::typography::{body, meta};
use systemprompt_ui_components::{focus, motion};
use systemprompt_ui_sections::conversation::model::{ArtifactCard, Line};
use systemprompt_ui_sections::conversation::naming::agent_display;
use systemprompt_ui_sections::conversation::transcript::{Transcript, TranscriptLoad};
use systemprompt_ui_sections::conversation::{
    ConversationCapability, ConversationIntent as I, ConversationPort, ConversationState, Follow,
};

use super::strings::ConversationWords as W;
use super::{ConversationHost, cards, held, lines};

pub const TRANSCRIPT_KEY: &str = "transcript";
pub const JUMP_KEY: &str = "jump-to-latest";

/// What the page gives the transcript besides its state.
#[derive(Debug)]
pub struct TranscriptLook<P> {
    pub size: SizeClass,
    pub width: f32,
    pub reduced: bool,
    // Why: whether this host decides approvals; without it a held call is
    // shown with no Allow or Deny.
    pub decides: bool,
    pub link: fn(&mut P, &str),
    // Why: a host that holds artifact bodies draws them inline; None, or an
    // answer of None for one card, keeps the card that opens its page.
    pub artifact: Option<ArtifactDraw>,
}

/// How a host draws one artifact card inline in place of the card.
#[derive(Clone)]
pub struct ArtifactDraw(pub Rc<DrawCard>);

pub type DrawCard = dyn Fn(&Tokens, SizeClass, &ArtifactCard) -> Option<El>;

impl std::fmt::Debug for ArtifactDraw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtifactDraw").finish_non_exhaustive()
    }
}

fn drawn<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    (index, line): (usize, &Line),
    host: ConversationHost<P>,
    look: &TranscriptLook<P>,
) -> El {
    let locale = state.locale;
    match line {
        Line::Mine { text, at } => lines::mine(
            t,
            locale,
            (index, look.width, look.size),
            (text, at.as_deref()),
            host.send,
        ),
        Line::Reply { text, complete } => lines::reply(
            t,
            locale,
            (index, look.reduced),
            (text, *complete),
            (host.send, look.link),
        ),
        Line::Tools(calls) => {
            let open = state.tools_open.contains(&index);
            cards::tools(t, locale, (index, look.size, open), calls, host.send)
        },
        Line::Plan(steps) => cards::plan(t, locale, (index, look.size), steps),
        Line::Artifact(made) => {
            let inline_draw = look.artifact.as_ref();
            if let Some(inline) = inline_draw.and_then(|draw| (draw.0)(t, look.size, made)) {
                return inline;
            }
            let opens = state.can(ConversationCapability::Artifacts);
            cards::artifact(t, locale, (index, look.size, opens), made, host.send)
        },
    }
}

// Why: an open conversation with nothing said yet shows who it is with, so
// the page is never blank while its first message is on its way.
fn empty(t: &Tokens, size: SizeClass, agent: &str) -> El {
    col()
        .key("chat-empty")
        .w_full()
        .items_center()
        .gap(t.layout.space.sm)
        .py(t.layout.space.xl)
        .label(agent.to_owned())
        .child(Avatar::new(agent, agent).build(t))
        .child(
            body(t, size, agent)
                .color(t.phone.text_tertiary)
                .a11y_hidden(),
        )
}

fn callouts<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    open: &Transcript,
    size: SizeClass,
    host: ConversationHost<P>,
) -> Vec<El> {
    let locale = state.locale;
    let send = host.send;
    let mut out = Vec::new();
    if let TranscriptLoad::Failed { cause } = &open.load {
        out.push(
            Callout::new(
                "chat-unopened",
                CalloutTone::Danger,
                W::OpenFailed.text(locale),
                cause.clone(),
            )
            .size_class(size)
            .build(t),
        );
    }
    if let Some(problem) = &open.send_failed {
        out.push(
            Callout::new(
                "chat-fault",
                CalloutTone::Danger,
                W::SendFailed.text(locale),
                problem.text(locale),
            )
            .next_step(W::DraftKept.text(locale))
            .size_class(size)
            .action(W::TryAgain.text(locale), move |p: &mut P| {
                send(p, I::RetrySend);
            })
            .build(t),
        );
    }
    if let Some(why) = &open.ended {
        out.push(
            Callout::new(
                "chat-ended",
                CalloutTone::Danger,
                W::Ended.text(locale),
                why.clone(),
            )
            .next_step(W::EndedNext.text(locale))
            .size_class(size)
            .action(W::NewChat.text(locale), move |p: &mut P| {
                send(p, I::NewChat);
            })
            .build(t),
        );
    }
    out
}

fn rows<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    open: &Transcript,
    host: ConversationHost<P>,
    look: &TranscriptLook<P>,
) -> El {
    let sp = &t.layout.space;
    let size = look.size;
    let decide = look.decides.then_some(host.decide);
    let spoken = open.lines.iter().enumerate().map(|(index, line)| {
        let el = drawn(t, state, (index, line), host, look);
        // Why: only a line that arrived since the last read enters; its
        // content lands at once inside it, so a streaming reply never fades.
        let enters = index >= open.settled && !matches!(line, Line::Tools(_));
        if enters { motion::entrance(t, el) } else { el }
    });
    let mut column = col()
        .key("transcript-rows")
        .w_full()
        .px(if size.is_compact() { sp.md } else { sp.xl })
        .pt(sp.sm)
        .pb(sp.md)
        .gap(sp.md)
        .live_region(LiveRegion::Polite)
        .children(spoken)
        .children(
            open.held
                .iter()
                .map(|call| held::held(t, state.locale, size, call, decide)),
        );
    if open.lines.is_empty() && open.held.is_empty() && open.load != TranscriptLoad::Loading {
        column = column.child(empty(t, size, &agent_display(&open.agent)));
    }
    column.children(callouts(t, state, open, size, host))
}

// Why: shown only while the reader is scrolled up; it says when something
// arrived since, and a press returns to the newest line and follows again.
fn jump<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    size: SizeClass,
    host: ConversationHost<P>,
) -> Option<El> {
    let Follow::Reading { unseen } = state.follow else {
        return None;
    };
    let p = &t.phone;
    let sp = &t.layout.space;
    let words = if unseen {
        W::NewMessages
    } else {
        W::JumpToLatest
    };
    let send = host.send;
    let pill = row()
        .key(JUMP_KEY)
        .role("button")
        .label(words.text(state.locale))
        .min_h(size.hit_target(t))
        .px(sp.md)
        .gap(sp.xxs)
        .center_y()
        .radius(t.layout.radius_full)
        .fill(p.raised)
        .border(t.layout.hairline, p.hairline)
        .focusable(true)
        .press_fill(p.pressed)
        .child(
            icon(t.kit.glyph.chevron_down, t.icons.sm)
                .color(p.text_secondary)
                .a11y_hidden(),
        )
        .children(unseen.then(|| {
            meta(t, size, words.text(state.locale))
                .color(p.text)
                .a11y_hidden()
        }))
        .on_press_tx(move |p: &mut P, tx: &mut Tx| {
            tx.scroll_to_bottom_instant(TRANSCRIPT_KEY);
            send(p, I::JumpToLatest);
        });
    let layer = col()
        .key("jump-layer")
        .absolute(sp.none, sp.none)
        .w_full()
        .h_full()
        .justify_end()
        .items_center()
        .pb(sp.sm)
        .child(motion::entrance(
            t,
            motion::pressable(t, focus::ring(t, pill)),
        ));
    Some(layer)
}

// Why: the box the transcript scrolls in, following its newest line while
// the reader is there. `on_scroll` hears every move, so the host can tell
// the section when the reader leaves the newest line and returns to it.
pub fn transcript_page<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    open: &Transcript,
    (host, look): (ConversationHost<P>, &TranscriptLook<P>),
    on_scroll: impl Fn(ScrollPos) + 'static,
) -> El {
    let scroll = ScrollArea::new(TRANSCRIPT_KEY)
        .label(W::Conversation.text(state.locale))
        .follow_end()
        .child(rows(t, state, open, host, look))
        .build(t)
        .on_scroll_offset(on_scroll);
    col()
        .key("transcript-box")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .child(scroll)
        .children(jump(t, state, look.size, host))
}
