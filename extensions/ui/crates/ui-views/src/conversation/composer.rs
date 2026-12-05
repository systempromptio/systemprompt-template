//! The composer over the section's draft.
//!
//! It draws the capsule that grows with its text, the agent a new conversation
//! starts with (a press opens the picker), Stop in Send's place while a reply
//! streams, and a mention and an attach control only where the host serves
//! them. Under it, what an empty conversation offers to start from.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::composer::{Composer, ComposerActions, SendState};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Haptic, Icon, TextEdit, Tx, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::body;
use systemprompt_ui_components::{focus, glyphs, grouped, motion};
use systemprompt_ui_sections::conversation::model::{Attachment, AttachmentStanding};
use systemprompt_ui_sections::conversation::transcript::Turn;
use systemprompt_ui_sections::conversation::{
    Capability, ConversationIntent as I, ConversationPort, ConversationState,
};

use super::Dispatch;
use super::strings::ConversationWords as W;

pub const COMPOSER_KEY: &str = "composer";
pub const MENTION_KEY: &str = "composer-mention";
pub const ATTACH_KEY: &str = "composer-attach";

/// What the page puts into the composer besides the section's state.
#[derive(Default)]
pub struct ComposerSlots {
    // Why: a control in Send's place while the draft is empty (a phone's
    // mic), and the placeholder that goes with it.
    pub trailing: Option<El>,
    pub placeholder: Option<String>,
    // Why: why nothing can be sent now; the capsule says it in the field's
    // stead.
    pub unavailable: Option<String>,
    // Why: the agent chip as one end of the flight to the page a send opens.
    pub flight: Option<(String, String)>,
}

impl std::fmt::Debug for ComposerSlots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComposerSlots").finish_non_exhaustive()
    }
}

fn draft<P: ConversationPort>(port: &mut P) -> &mut TextEdit {
    &mut port.conversation().draft
}

// Why: what the send control can do now, which a host's own trailing
// control (a mic) reads too.
#[must_use]
pub fn send_state(state: &ConversationState) -> SendState {
    let turn = state.open.as_ref().map_or(Turn::Idle, |open| open.turn);
    SendState::of(
        &state.draft.text,
        turn == Turn::Sending,
        turn == Turn::Streaming,
        turn == Turn::Stopping,
    )
}

fn control<P: ConversationPort + 'static>(
    t: &Tokens,
    (key, glyph, words): (&'static str, &'static Icon, &str),
    send: Dispatch<P>,
    intent: I,
) -> El {
    IconButtonProps::new(key, glyph, words)
        .kind(IconButtonKind::Ghost)
        .view(t, move |p: &mut P| send(p, intent.clone()))
        .min_h(SizeClass::Compact.hit_target(t))
        .min_w(SizeClass::Compact.hit_target(t))
}

fn attachment<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    (at, held): (usize, &Attachment),
    send: Dispatch<P>,
) -> El {
    let name = held.name.as_str();
    let label = match &held.standing {
        AttachmentStanding::Ready => name.to_owned(),
        AttachmentStanding::Uploading { percent } => W::Uploading.say(
            locale,
            &[("name", name), ("percent", percent.to_string().as_str())],
        ),
        AttachmentStanding::Refused { reason } => {
            W::AttachmentRefused.say(locale, &[("name", name), ("why", reason.as_str())])
        },
    };
    Chip::new(format!("attachment-{at}"), label)
        .glyph(&kit_glyphs::CLOSE)
        .on_press(move |p: &mut P| send(p, I::Detach(at)))
        .build(t)
        .label(W::RemoveAttachment.say(locale, &[("name", name)]))
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub fn composer<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    send: Dispatch<P>,
    slots: ComposerSlots,
) -> El {
    let locale = state.locale;
    let placeholder = slots
        .placeholder
        .unwrap_or_else(|| W::Ask.text(locale).to_owned());
    let mut props = Composer::new(COMPOSER_KEY, W::Message.text(locale))
        .placeholder(placeholder)
        .state(send_state(state));
    // Why: an open conversation keeps its agent (the bar names it), so the
    // chip is there only where a send starts a new one.
    let agent = state.starting_agent().filter(|_| state.open.is_none());
    if let Some(agent) = agent.filter(|a| !a.name.is_empty()) {
        props = props.agent(agent.label());
    }
    if state.can(Capability::Mentions) {
        let words = W::Mention.text(locale);
        props = props.control(control(
            t,
            (MENTION_KEY, &glyphs::PEOPLE, words),
            send,
            I::OpenMentions,
        ));
    }
    if state.can(Capability::Attachments) {
        let words = W::Attach.text(locale);
        props = props.control(control(
            t,
            (ATTACH_KEY, &glyphs::UPLOAD, words),
            send,
            I::Attach,
        ));
    }
    if let Some(reason) = slots.unavailable {
        props = props.unavailable(reason);
    } else if let Some(end) = slots.trailing {
        props = props.trailing(end);
    }
    if let Some((place, id)) = slots.flight {
        props = props.connect(place, id);
    }
    let capsule = props.view(
        t,
        &state.draft,
        draft::<P>,
        ComposerActions {
            agent: move |p: &mut P, tx: &mut Tx| {
                tx.haptic(Haptic::Selection);
                send(p, I::OpenAgents);
            },
            send: move |p: &mut P| send(p, I::Send),
            stop: move |p: &mut P| send(p, I::Stop),
        },
    );
    if state.attachments.is_empty() {
        return capsule;
    }
    let held = row()
        .key("composer-attachments")
        .w_full()
        .gap(t.layout.space.xs)
        .wrap()
        .children(
            state
                .attachments
                .iter()
                .enumerate()
                .map(|(at, held)| attachment(t, locale, (at, held), send)),
        );
    col()
        .key("composer-stack")
        .w_full()
        .gap(t.layout.space.xs)
        .child(held)
        .child(capsule)
}

// Why: what an empty conversation offers to start from: each becomes the
// draft, so the person reads it before it is sent. They enter one after
// another.
pub fn suggestions<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    size: SizeClass,
    send: Dispatch<P>,
) -> Option<El> {
    if state.suggestions.is_empty() {
        return None;
    }
    let p = &t.phone;
    let sp = &t.layout.space;
    let rows = state.suggestions.iter().enumerate().map(|(at, words)| {
        let said = words.clone();
        let pill = row()
            .key(format!("idea-{at}"))
            .role("button")
            .label(words.clone())
            .w_full()
            .min_h(size.hit_target(t))
            .px(sp.md)
            .py(sp.xs)
            .center_y()
            .radius(t.kit.radius.lg)
            .border(t.layout.hairline, p.hairline)
            .fill(p.raised)
            .focusable(true)
            .press_fill(p.pressed)
            .child(
                body(t, size, words.clone())
                    .color(p.text_body)
                    .wrap()
                    .shrink()
                    .a11y_hidden(),
            )
            .on_press(move |p: &mut P| send(p, I::Suggest(said.clone())));
        let slot = col()
            .key(format!("idea-slot-{at}"))
            .w_full()
            .child(motion::still(motion::pressable(t, focus::ring(t, pill))));
        motion::staggered(t, slot, at)
    });
    Some(
        col()
            .key("ideas")
            .w_full()
            .gap(sp.xs)
            .child(grouped::section_label(
                t,
                "ideas-heading",
                W::TryAsking.text(state.locale),
            ))
            .children(rows),
    )
}
