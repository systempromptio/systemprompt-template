//! The kit's single components for what views used to draw several ways:
//! the type scale, chips and the notice grammar.

use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::notice::{Callout, CalloutTone, ConnectionStrip, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography::{TextRole, role};

use crate::story::{Story, ignore, page};

const LABELS: [&str; 6] = ["Draft", "New", "Synced", "Not synced", "Conflict", "Beta"];

fn type_scale(t: &Tokens, class: SizeClass) -> El {
    let names = [
        "1,024 figure",
        "Page title",
        "Section title",
        "Session title",
        "Body copy that runs as a sentence.",
        "Body strong",
        "Meta: 2 h ago, 3 files",
        "Caption under a control",
        "mono: ctx_4f1a9c2e",
    ];
    let mut list = col().key("scale").gap(t.layout.space.xs);
    for (i, (which, copy)) in TextRole::ALL.into_iter().zip(names).enumerate() {
        list = list.child(role(t, class, which, copy).key(format!("role-{i}")));
    }
    page(t, list)
}

fn chips(t: &Tokens) -> El {
    let s = &t.layout.space;
    let mut sm = row().gap(s.xs);
    let mut md = row().gap(s.xs);
    for (i, tone) in ChipTone::ALL.into_iter().enumerate() {
        sm = sm.child(Chip::new(format!("sm-{i}"), LABELS[i]).tone(tone).build(t));
        md = md.child(
            Chip::new(format!("md-{i}"), LABELS[i])
                .tone(tone)
                .size(ChipSize::Md)
                .build(t),
        );
    }
    page(t, col().key("chips").gap(s.md).child(sm).child(md))
}

fn filters(t: &Tokens) -> El {
    let s = &t.layout.space;
    let chip = |key: &str, label: &str, selected: bool, count: u32| {
        Chip::new(key.to_owned(), label.to_owned())
            .size(ChipSize::Md)
            .tone(ChipTone::AccentSubtle)
            .count(count)
            .selected(selected)
            .on_press(ignore)
            .build(t)
    };
    page(
        t,
        row()
            .key("filters")
            .gap(s.xs)
            .child(chip("all", "All", true, 12))
            .child(chip("decisions", "Decisions", false, 4))
            .child(chip("people", "People", false, 8)),
    )
}

fn notices(t: &Tokens) -> El {
    let s = &t.layout.space;
    page(
        t,
        col()
            .gap(s.lg)
            .child(
                ConnectionStrip::new("The instance is unreachable")
                    .saved("Your draft was saved 2 min ago")
                    .action("Try again", ignore)
                    .build(t),
            )
            .child(
                InlineNotice::new("models-failed", "Models did not load.")
                    .action("Retry", ignore)
                    .build(t),
            ),
    )
}

fn callout(t: &Tokens, tone: CalloutTone) -> El {
    let (title, cause, next) = match tone {
        CalloutTone::Danger => (
            "The change was rolled back",
            "The instance refused the new rule set: the read rule names a scope that does not exist.",
            "Fix the scope, then save again.",
        ),
        CalloutTone::Warning => (
            "Sign-in needs a new code",
            "The code you entered expired before it was used.",
            "Ask for a new code; it lasts ten minutes.",
        ),
        CalloutTone::Info => (
            "Your organisation manages this rule",
            "Changes here apply to you only once an admin allows them.",
            "Ask an admin to change the organisation policy.",
        ),
    };
    page(
        t,
        Callout::new("callout", tone, title, cause)
            .next_step(next)
            .action("Open settings", ignore)
            .build(t),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "type/scale",
        "Type scale",
        "scale",
        "Every text role from figure to mono at the desktop size.",
        |t, _| type_scale(t, SizeClass::Regular)
    ),
    compact_story!(
        "type/compact",
        "Type scale, phone",
        "scale",
        "Every text role at the phone size: nothing under 13 pt.",
        |t, _| type_scale(t, SizeClass::Compact)
    ),
    story!(
        "chip/tones",
        "Chip",
        "chips",
        "Status chips in every tone at both sizes: one pill shape, the label clear of the border.",
        |t, _| chips(t)
    ),
    story!(
        "chip/filters",
        "Chip, filters",
        "all",
        "Filter chips with counts; the selected one takes the tone's subtle fill, never the accent.",
        |t, _| filters(t)
    ),
    story!(
        "chip/focused",
        "Chip, focused",
        "all",
        "A filter chip under keyboard focus, drawing the kit's one ring.",
        1,
        |t, _| filters(t)
    ),
    story!(
        "notice/inline",
        "Notices",
        "models-failed",
        "The connection strip with its saved time and one action, and an inline notice for a list that failed.",
        |t, _| notices(t)
    ),
    story!(
        "callout/danger",
        "Callout, danger",
        "callout",
        "A blocking failure: title, cause, next step and one action.",
        |t, _| callout(t, CalloutTone::Danger)
    ),
    story!(
        "callout/warning",
        "Callout, warning",
        "callout",
        "A warning that stops the flow until it is read.",
        |t, _| callout(t, CalloutTone::Warning)
    ),
    story!(
        "callout/info",
        "Callout, info",
        "callout",
        "A refusal explained, with the next step.",
        |t, _| callout(t, CalloutTone::Info)
    ),
];
