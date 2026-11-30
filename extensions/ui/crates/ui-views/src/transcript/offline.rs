//! The transcript offline: when the shown content was saved and why the
//! session is out of reach, and what waits to send.

use systemprompt_screens::optimistic::ActionKind;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, text};
use systemprompt_ui_components::typography::TextRole;

use super::{TranscriptState, clock, strings};

fn line(t: &Tokens, size: SizeClass, key: &str, words: String, label: Option<String>) -> El {
    let el = text(words.clone())
        .key(key.to_owned())
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
        .w_full();
    match label {
        Some(label) => el.role("text").label(label),
        None => el,
    }
}

// Why: the frame's connection strip is the one place that says the
// instance is out of reach (with its Retry); here the content says what it
// is: when it was saved and why, and what waits to send. A queued decision
// is drawn on its own card, where it can lapse.
pub fn offline_banner(t: &Tokens, size: SizeClass, state: &TranscriptState) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut note = col()
        .key("offline")
        .role("status")
        .label(strings::OFFLINE_TITLE)
        .live_region(LiveRegion::Polite)
        .w_full()
        .px(s.sm)
        .gap(s.xxs)
        .border_sides(
            [s.none, s.none, s.none, t.icons.stroke],
            Tone::Warning.colors(t).fg,
        );
    if let Some(saved) = &state.saved {
        let ago = strings::ago(saved.now_ms - saved.at_ms);
        let words = strings::saved(&ago);
        let label = format!("{words}, {}", clock::absolute(saved.at_ms));
        note = note
            .child(line(t, size, "offline-saved", words, Some(label)))
            .child(
                text(saved.cause.clone())
                    .key("offline-cause")
                    .font(TextRole::Meta.style(t, size))
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full(),
            );
    }
    let decision = |k: ActionKind| {
        matches!(
            k,
            ActionKind::Approve | ActionKind::Deny | ActionKind::Widen
        )
    };
    match state.queue.as_ref().filter(|q| q.count > 0) {
        Some(queue) => {
            let items: Vec<&str> = queue
                .items
                .iter()
                .filter(|i| !decision(i.kind))
                .map(|i| strings::action(i.kind))
                .collect();
            note = note
                .child(line(
                    t,
                    size,
                    "offline-queue",
                    strings::queued(queue.count),
                    None,
                ))
                .child(col().key("offline-queue-items").w_full().pl(s.sm).children(
                    items.into_iter().enumerate().map(|(i, item)| {
                        line(t, size, &format!("queued-{i}"), item.to_owned(), None)
                    }),
                ));
            if queue.items.iter().any(|i| decision(i.kind)) {
                note = note.child(line(
                    t,
                    size,
                    "offline-decisions",
                    strings::DECISIONS_ON_CARDS.to_owned(),
                    None,
                ));
            }
            note = note.child(line(
                t,
                size,
                "offline-next",
                strings::QUEUE_NEXT.to_owned(),
                None,
            ));
        },
        None => {
            note = note.child(line(
                t,
                size,
                "offline-next",
                strings::OFFLINE.to_owned(),
                None,
            ))
        },
    }
    // Why: a strip of its own above the list, ruled off, so the list's top
    // fade reads as the list's and not as text under the note.
    col()
        .key("offline-column")
        .w_full()
        .py(s.sm)
        .fill(k.c.surface_raised)
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(note)
}

pub fn offline_empty(t: &Tokens, size: SizeClass, state: &TranscriptState) -> El {
    col()
        .key("transcript-offline")
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(offline_banner(t, size, state))
}
