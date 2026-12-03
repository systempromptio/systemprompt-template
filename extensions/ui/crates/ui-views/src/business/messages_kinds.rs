//! What tells a conversation's senders apart: the mode label with its
//! glyph, an agent's badge, the line an agent wrote for a person, and the
//! quiet monospaced drawing of an agent-to-agent thread that keeps its last
//! few lines and folds the rest. Every kind carries words as well as its
//! look, so no sender is told apart by colour alone.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::common::action;
use super::strings::{BizWords as W, say, word};
use super::{ConversationMode, MessageLine, MessagesIntent, ThreadView};
use crate::governance::muted_line;

const MACHINE_TAIL: usize = 4;

pub(super) fn mode_chip(t: &Tokens, key: String, mode: ConversationMode, l: Locale) -> El {
    let (label, glyph) = match mode {
        ConversationMode::H2h => (W::ModeH2h, &glyphs::PEOPLE),
        ConversationMode::A2h => (W::ModeA2h, &glyphs::AGENT),
        ConversationMode::A2a => (W::ModeA2a, &glyphs::TERMINAL),
    };
    Chip::new(key, word(l, label))
        .glyph(glyph)
        .quiet(true)
        .build(t)
}

fn agent_badge(t: &Tokens, key: String, l: Locale) -> El {
    Chip::new(key, word(l, W::AgentBadge))
        .glyph(&glyphs::AGENT)
        .tone(ChipTone::Info)
        .build(t)
}

fn files(t: &Tokens, key: &str, m: &MessageLine, l: Locale) -> El {
    let chips = m.attachments.iter().enumerate().map(|(i, name)| {
        Chip::new(
            format!("{key}-file-{i}"),
            say(l, W::Attachment, &[("name", name.as_str())]),
        )
        .build(t)
    });
    row()
        .key(format!("{key}-files"))
        .gap(t.layout.space.xxs)
        .children(chips)
}

// Why: a message an agent wrote for a person sits on a raised block with the
// agent's badge and the words "written by <agent> for <person>", so it
// never reads as the person's own.
pub(super) fn agent_line(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
    let key = format!("message-{}", m.id.0);
    let s = &t.layout.space;
    let agent = m
        .agent
        .clone()
        .unwrap_or_else(|| word(l, W::AgentBadge).to_owned());
    let by = say(
        l,
        W::WrittenBy,
        &[("agent", agent.as_str()), ("person", m.author.as_str())],
    );
    let meta = format!("{by}, {}", m.when);
    let body = if m.deleted {
        muted_line(
            t,
            &format!("{key}-deleted"),
            word(l, W::MessageDeleted),
            size,
        )
    } else {
        typography::body(t, size, m.body.clone()).wrap()
    };
    col()
        .key(key.clone())
        .label(format!("{meta}: {}", m.body))
        .w_full()
        .gap(s.xxs)
        .px(s.sm)
        .py(s.xs)
        .radius(t.layout.control_radius)
        .fill(t.kit.c.layer_01)
        .child(
            row()
                .key(format!("{key}-meta"))
                .gap(s.xs)
                .center_y()
                .child(agent_badge(t, format!("{key}-agent"), l))
                .child(
                    typography::meta(t, size, meta)
                        .key(format!("{key}-by"))
                        .wrap()
                        .shrink(),
                ),
        )
        .child(body)
        .child(files(t, &key, m, l))
}

fn machine_line(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
    let key = format!("message-{}", m.id.0);
    let who = m
        .agent
        .clone()
        .unwrap_or_else(|| word(l, W::AgentBadge).to_owned());
    let meta = format!("{who}, {}", m.when);
    let body = if m.deleted {
        word(l, W::MessageDeleted).to_owned()
    } else {
        m.body.clone()
    };
    col()
        .key(key.clone())
        .label(format!("{meta}: {body}"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::mono(t, size, meta).key(format!("{key}-meta")))
        .child(
            typography::mono(t, size, body)
                .key(format!("{key}-body"))
                .wrap(),
        )
        .child(files(t, &key, m, l))
}

// Why: an agents-only thread says that both sides are agents and that a
// person may step in, then keeps its last few lines; the rest fold behind
// one press that says how many there are.
pub(super) fn machine_thread<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let total = thread.messages.len();
    let folded = total.saturating_sub(MACHINE_TAIL);
    let hidden = if thread.earlier_shown { 0 } else { folded };
    let toggle = (folded > 0).then(|| {
        let label = if thread.earlier_shown {
            word(l, W::MachineFewer).to_owned()
        } else {
            say(
                l,
                W::MachineEarlier,
                &[("count", folded.to_string().as_str())],
            )
        };
        action(
            t,
            ("thread-earlier", label.as_str()),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::ToggleEarlier,
            size,
        )
    });
    col()
        .key("thread-machine")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::meta(t, size, word(l, W::MachineNote))
                .key("thread-machine-note")
                .label(word(l, W::MachineNote))
                .wrap(),
        )
        .children(toggle)
        .children(
            thread.messages[hidden..]
                .iter()
                .map(|m| machine_line(t, (m, l), size)),
        )
}
