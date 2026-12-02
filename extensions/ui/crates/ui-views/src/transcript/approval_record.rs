//! A settled request as the conversation keeps it: one quiet line on the
//! call's place (the glyph, the outcome and the exact subject), and the
//! outcome as a request's own page shows it where its answers stood. The
//! outcome reads decided, decided elsewhere, timed out or no longer held.
//! A deny is said on the tool's own row, so its record draws a line only
//! when the person gave a reason, and then only the reason.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, Icon, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::approval_model::{ApprovalDecision, ApprovalOutcome, ApprovalRecord};
use super::strings::{self, TranscriptWords as W};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;

// Why: what a settled request reads as: its tone, its glyph and its words.
fn verdict(lang: Locale, outcome: &ApprovalOutcome) -> (Tone, &'static Icon, String) {
    match outcome {
        ApprovalOutcome::Decided(decision) => (
            tone(*decision),
            glyph(*decision),
            strings::decided(lang, *decision),
        ),
        ApprovalOutcome::DecidedElsewhere { decision, by } => (
            tone(*decision),
            glyph(*decision),
            strings::decided_elsewhere(lang, *decision, by.as_deref()),
        ),
        ApprovalOutcome::NotFound => (
            Tone::Neutral,
            &glyphs::DASH,
            W::NotFound.text(lang).to_owned(),
        ),
        ApprovalOutcome::TimedOut => (
            Tone::Neutral,
            &glyphs::DASH,
            W::TimedOut.text(lang).to_owned(),
        ),
    }
}

fn ink(t: &Tokens, tone: Tone) -> Color {
    if tone == Tone::Neutral {
        t.kit.c.icon_muted
    } else {
        tone.colors(t).fg
    }
}

// Why: an answered request in the conversation is one quiet line, not a
// card: the glyph, the decision and the exact subject, in the meta role,
// so the record is there to read and never competes with the replies.
pub(super) fn record(t: &Tokens, lang: Locale, record: &ApprovalRecord, size: SizeClass) -> El {
    if record.outcome == ApprovalOutcome::Decided(ApprovalDecision::Denied) {
        return record
            .reason
            .as_deref()
            .map_or_else(col, |reason| denial(t, lang, (&record.call, reason), size));
    }
    let k = &t.kit;
    let s = &t.layout.space;
    let (tone, glyph, words) = match &record.outcome {
        ApprovalOutcome::Decided(d) => (
            tone(*d),
            glyph(*d),
            strings::decision(*d).text(lang).to_owned(),
        ),
        outcome => verdict(lang, outcome),
    };
    let subject = record.request.patterns.join(", ");
    let label = if subject.is_empty() {
        words.clone()
    } else {
        format!("{words}: {subject}")
    };
    row()
        .key(format!("approval-record-{}", record.call))
        .w_full()
        .child(
            row()
                .key("approval-outcome")
                .role("status")
                .label(label)
                .w_full()
                .gap(s.xs)
                .center_y()
                .child(icon(glyph, t.icons.sm).color(ink(t, tone)).a11y_hidden())
                .child(
                    text(words)
                        .font(TextRole::Meta.style(t, size))
                        .color(k.c.text_muted)
                        .a11y_hidden(),
                )
                .child(
                    text(subject)
                        .font(TextRole::Mono.style(t, size))
                        .color(k.c.text_muted)
                        .truncate()
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .a11y_hidden(),
                ),
        )
}

// Why: the person's own words for a deny, one quiet line under the tool's
// row; the reason wraps rather than hides, as it is the point of the line.
fn denial(t: &Tokens, lang: Locale, (call, reason): (&str, &str), size: SizeClass) -> El {
    let words = W::DeniedBecause.say(lang, &[("reason", reason)]);
    row().key(format!("approval-record-{call}")).w_full().child(
        text(words.clone())
            .key("approval-reason")
            .role("status")
            .label(words)
            .font(TextRole::Meta.style(t, size))
            .color(t.kit.c.text_muted)
            .wrap()
            .w_full(),
    )
}

// Why: the outcome takes the action row's height, so a page that lands
// decided keeps its size and moves nothing around it.
pub(super) fn outcome(t: &Tokens, lang: Locale, outcome: &ApprovalOutcome, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (tone, glyph, words) = verdict(lang, outcome);
    row()
        .key("approval-outcome")
        .role("status")
        .label(words.clone())
        .w_full()
        .min_h(look::control_height(t, size))
        .gap(s.xs)
        .center_y()
        .child(icon(glyph, t.icons.sm).color(ink(t, tone)).a11y_hidden())
        .child(
            text(words)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
}

const fn tone(decision: ApprovalDecision) -> Tone {
    match decision {
        ApprovalDecision::Denied => Tone::Danger,
        _ => Tone::Success,
    }
}

const fn glyph(decision: ApprovalDecision) -> &'static Icon {
    match decision {
        ApprovalDecision::Denied => &glyphs::CIRCLE_X,
        _ => &glyphs::CHECK_SMALL,
    }
}
