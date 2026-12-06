//! One fact as grouped Compact content, for a host that pushes a fact's own
//! page: the statement and where it stands, what the read says about it, what
//! may be done to it (the erasure last), its fields and its timeline.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::brain::{
    BrainIntent, BrainState, FactAct, FactOpen, FactRow, TimelineLine,
};

use super::look::{act_key, act_words, change_words, mark, moved_words, origin_words, when};
use super::words::BrainCards as W;
use super::{At, Section, action, notice};
use crate::compact::{empty_line, skeleton_card};

pub const FACT_CARD_KEY: &str = "brain-fact-card";

fn card(t: &Tokens, key: &str, label: String, children: Vec<El>) -> El {
    let sp = &t.layout.space;
    col()
        .key(key.to_owned())
        .role("group")
        .label(label)
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(t.phone.grouped_card)
        .radius(t.kit.radius.md)
        .children(children)
}

fn pair(t: &Tokens, size: SizeClass, key: &str, name: &str, value: &str) -> El {
    col()
        .key(format!("fact-{key}"))
        .label(format!("{name}: {value}"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, name.to_owned()).a11y_hidden())
        .child(
            typography::body(t, size, value.to_owned())
                .key(format!("fact-{key}-value"))
                .wrap()
                .a11y_hidden(),
        )
}

fn head(t: &Tokens, fact: &FactRow, (_, size, l): At) -> El {
    let status = super::status_words(fact.status).text(l);
    let mut marks = vec![mark(t, "fact-status".to_owned(), fact.status, l, size)];
    if fact.pinned {
        marks.push(typography::meta(t, size, W::Pinned.text(l)).key("fact-pinned"));
    }
    card(
        t,
        FACT_CARD_KEY,
        format!("{status}: {}", fact.statement),
        vec![
            typography::item_title(t, size, fact.statement.clone())
                .key("fact-statement")
                .wrap()
                .a11y_hidden(),
            row()
                .key("fact-marks")
                .gap(t.layout.space.md)
                .center_y()
                .children(marks),
        ],
    )
}

fn about(t: &Tokens, fact: &FactRow, (now, size, l): At) -> El {
    let observed = when(l, fact.observed, now);
    let updated = when(l, fact.updated, now);
    let held = [
        ("subject", W::FactSubject, fact.subject.as_str()),
        ("kind", W::FactKind, fact.kind.as_str()),
        ("source", W::FactSource, origin_words(&fact.origin, l)),
        ("observed", W::FactObserved, observed.as_str()),
        ("updated", W::FactUpdated, updated.as_str()),
    ];
    let rows = held
        .into_iter()
        .filter(|(_, _, value)| !value.is_empty())
        .map(|(key, name, value)| pair(t, size, key, name.text(l), value))
        .collect();
    card(t, "brain-fact-about", W::About.text(l).to_owned(), rows)
}

fn fields(t: &Tokens, fact: &FactRow, (_, size, l): At) -> Vec<El> {
    let title = W::Fields.text(l);
    let label = grouped::section_label(t, "brain-fact-fields-title", title);
    if fact.fields.is_empty() {
        let none = empty_line(t, "brain-fact-no-fields", W::NoFields.text(l).to_owned());
        return vec![label, none];
    }
    let rows = fact
        .fields
        .iter()
        .enumerate()
        .map(|(i, field)| pair(t, size, &format!("field-{i}"), &field.name, &field.value))
        .collect();
    vec![label, card(t, "brain-fact-fields", title.to_owned(), rows)]
}

fn revision(t: &Tokens, line: &TimelineLine, (now, _, l): At) -> El {
    let change = change_words(line.change).text(l);
    let age = when(l, line.at, now);
    let by = match &line.actor {
        Some(actor) => format!("{actor} · {age}"),
        None => age,
    };
    let under = match &line.moved {
        Some(moved) => format!("{} · {by}", moved_words(moved, l)),
        None => by,
    };
    GroupedRow::new(format!("fact-revision-{}", line.revision), change)
        .subtitle(under.clone())
        .label(format!("{change}, {under}"))
        .build(t)
}

fn timeline(t: &Tokens, open: &FactOpen, at: At) -> Vec<El> {
    let (_, size, l) = at;
    let label = grouped::section_label(t, "brain-fact-timeline-title", W::Timeline.text(l));
    let body = match (&open.timeline, open.failed) {
        (Some(lines), _) if !lines.is_empty() => {
            GroupedCard::new("brain-fact-timeline", grouped::inset(t, None))
                .rows(lines.iter().map(|line| revision(t, line, at)))
                .build(t)
        },
        (Some(_), _) => empty_line(
            t,
            "brain-fact-no-timeline",
            W::NoTimeline.text(l).to_owned(),
        ),
        (None, Some(problem)) => {
            let words = W::FactUnread.say(l, &[("cause", &problem.text(l))]);
            InlineNotice::new("brain-fact-unread", words)
                .size_class(size)
                .build(t)
        },
        (None, None) => skeleton_card(t, "brain-fact-reading", W::Loading.text(l), None),
    };
    vec![label, body]
}

const fn act_kind(act: FactAct) -> ButtonKind {
    match act {
        FactAct::Confirm => ButtonKind::Primary,
        _ => ButtonKind::Secondary,
    }
}

// Why: one accent action (Confirm, when the fact offers it), the rest
// quiet, the erasure last and destructive, two to a line so the fact's own
// details stay on the first screen; while one is in flight the others wait.
fn acts<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    fact: &FactRow,
    (_, size, l): At,
    host: Section<S>,
) -> El {
    let waiting = state.acting.is_some() || state.saving.is_some();
    let quiet = ButtonKind::Secondary;
    let fixed = [
        action(
            t,
            ("brain-edit-fields", W::EditFields.text(l), quiet),
            (false, waiting, size),
            host,
            BrainIntent::EditFields,
        ),
        action(
            t,
            ("brain-erase", W::Erase.text(l), ButtonKind::Danger),
            (false, waiting, size),
            host,
            BrainIntent::AskErase,
        ),
    ];
    let mut buttons = fact
        .acts
        .iter()
        .map(|act| {
            let look = (act_key(*act), act_words(*act).text(l), act_kind(*act));
            let busy = state.acting == Some(*act);
            action(t, look, (busy, waiting, size), host, BrainIntent::Act(*act))
        })
        .chain(fixed);
    let gap = t.layout.space.sm;
    let mut pairs = Vec::new();
    while let Some(first) = buttons.next() {
        let pair = row().w_full().gap(gap).child(first.grow(1.0));
        pairs.push(pair.children(buttons.next().map(|second| second.grow(1.0))));
    }
    col()
        .key("brain-fact-actions")
        .role("group")
        .label(W::Actions.text(l))
        .w_full()
        .gap(gap)
        .children(pairs)
}

// Why: the page of the fact the section holds open; one it does not hold
// says so instead of a blank page.
pub fn fact_cards<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    now: chrono::DateTime<chrono::Utc>,
    size: SizeClass,
    host: Section<S>,
) -> Vec<El> {
    let l = state.locale;
    let at = (now, size, l);
    let (Some(open), Some(fact)) = (state.opened.as_ref(), state.open_row()) else {
        return vec![
            InlineNotice::new("brain-fact-gone", W::Gone.text(l).to_owned())
                .size_class(size)
                .build(t),
        ];
    };
    let mut out: Vec<El> = notice(t, state, size).into_iter().collect();
    out.push(head(t, fact, at));
    out.push(acts(t, state, fact, at, host));
    out.push(about(t, fact, at));
    out.extend(fields(t, fact, at));
    out.extend(timeline(t, open, at));
    out
}
