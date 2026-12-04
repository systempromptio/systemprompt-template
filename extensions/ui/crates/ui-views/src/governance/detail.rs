//! The inspector's governance detail: the rules in force for this session
//! with their source, and the recent decisions with their age. A denial says
//! which rule refused, the scope it covers, where it is set and offers Ask
//! for access in place. The live line is the session header's; the detail
//! is what opening it shows, in the inspector at Regular and Wide and as a
//! pushed page at Compact. An instance that does not admit governance gets
//! one line saying why in place of the detail.

use systemprompt_screens::config::Rule;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::rows::{decision_row, rule_row};
use super::states::{
    Failure, failed_in, muted_line, refused_in, skeleton_rows_in, stale_line_in, touch_height,
    two_line_height,
};
use super::strings::{self, GovernanceWords as W};
use super::{Dispatch, GovernanceDetail, GovernanceIntent, PageLoad};
use systemprompt_ui_components::locale::Locale;

pub const GOVERNANCE_KEY: &str = "governance-detail";

// Why: the placeholder counts are the rows a session most often opens on,
// so the loaded list lands where its skeleton stood.
const SKELETON_RULES: usize = 3;
const SKELETON_DECISIONS: usize = 4;

// Why: the detail's rows are flat with the medium inset, so the heading
// takes the same inset and stands over its rows' chips, in the section
// title step the centre's cards use so the pane reads with one hierarchy.
fn section(t: &Tokens, (key, size): (&str, SizeClass), title: &str, body: El) -> El {
    col()
        .key(key.to_owned())
        .role("list")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            row()
                .w_full()
                .pl(t.layout.space.md)
                .child(
                    typography::section_title(t, size, title.to_owned())
                        .key(format!("{key}-title"))
                        .role("heading")
                        .level(2)
                        .label(title.to_owned())
                        .truncate(),
                ),
        )
        .child(body)
}

pub(super) fn rules<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.line.locale;
    let body = if model.applied.is_empty() {
        // Why: the line stands at the rows' inset, under its heading's words.
        muted_line(t, "rules-empty", strings::word(l, W::NoRules), size).px(t.layout.space.md)
    } else {
        col().w_full().children(
            model
                .applied
                .iter()
                .map(|a| rule_row(t, a, (size, l), send)),
        )
    };
    section(t, ("governance-rules", size), strings::word(l, W::Rules), body)
}

fn decisions<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.line.locale;
    let body = if model.decisions.is_empty() {
        muted_line(t, "decisions-empty", strings::word(l, W::NoDecisions), size)
            .px(t.layout.space.md)
    } else {
        let mut rows = Vec::with_capacity(model.decisions.len());
        let mut last: Option<&str> = None;
        for d in &model.decisions {
            if let Some(group) = d.group.as_deref().filter(|g| last != Some(*g)) {
                rows.push(
                    typography::caption(t, size, group.to_owned())
                        .key(format!("decisions-group-{}", rows.len()))
                        .w_full()
                        .px(t.layout.space.md)
                        .pt(t.layout.space.sm),
                );
            }
            last = d.group.as_deref();
            rows.push(decision_row(t, d, (size, l), model.ask, send));
        }
        col().w_full().children(rows)
    };
    section(
        t,
        ("governance-decisions", size),
        strings::word(l, W::Decisions),
        body,
    )
}

// Why: a page-wide refusal has no decision row yet, so the ask names the
// rule by its permission and pattern.
fn ask_refused<S: 'static>(
    t: &Tokens,
    rule: &Rule,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let id = crate::transcript::RowRef(format!("{}:{}", rule.permission, rule.pattern));
    ButtonProps::new("governance-ask", strings::word(l, W::AskAccess))
        .kind(ButtonKind::Secondary)
        .view(t, move |state: &mut S| {
            send(state, GovernanceIntent::AskForAccess(id.clone()));
        })
        .min_h(touch_height(t, size))
}

// Why: the inspector draws on the raised surface, so its placeholders
// stand off that colour.
const fn surface(t: &Tokens) -> systemprompt_ui_components::theme::rune::Color {
    t.kit.c.surface_raised
}

// Why: a section's skeleton stands under its own heading, so the loaded
// list lands under the same title.
fn loading(t: &Tokens, (title, name): (W, &str), n: usize, (size, l): (SizeClass, Locale)) -> El {
    section(
        t,
        (&format!("governance-{name}"), size),
        strings::word(l, title),
        skeleton_rows_in(
            t,
            &format!("{name}-loading"),
            (n, two_line_height(t, size)),
            surface(t),
            l,
        ),
    )
}

pub fn detail<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    // Why: the pane's standard inset (Drive's and the Brain's gutter), so
    // this page's headings and rows line up with theirs; the rows inset
    // their content as far as the section headings do.
    let gutter = if size.is_compact() { s.md } else { s.lg };
    let l = model.line.locale;
    let mut el = col()
        .key(GOVERNANCE_KEY)
        .role("region")
        .label(strings::word(l, W::Detail))
        .w_full()
        .px(gutter)
        .py(s.md)
        .gap(s.lg);
    if let Some(why) = strings::not_admitted(l, model.admission) {
        return el.child(muted_line(t, "governance-not-admitted", why, size));
    }
    el = match &model.load {
        PageLoad::Loading => el
            .child(loading(t, (W::Rules, "rules"), SKELETON_RULES, (size, l)))
            .child(loading(
                t,
                (W::Decisions, "decisions"),
                SKELETON_DECISIONS,
                (size, l),
            )),
        PageLoad::Failed { cause } => {
            let retry = ButtonProps::new("governance-retry", strings::word(l, W::Retry))
                .kind(ButtonKind::Secondary)
                .view(t, move |state: &mut S| {
                    send(state, GovernanceIntent::RetryLoad);
                })
                .min_h(touch_height(t, size));
            el.child(failed_in(
                t,
                &Failure {
                    key: "governance-failed",
                    title: strings::word(l, W::Unavailable),
                    cause,
                },
                size,
                retry,
                l,
            ))
        },
        PageLoad::Refused(refusal) => {
            let ask = ask_refused(t, &refusal.rule, (size, l), send);
            el.child(refused_in(t, ("governance-refused", refusal), size, ask, l))
        },
        PageLoad::Offline | PageLoad::Ready | PageLoad::Empty => el
            .child(rules(t, model, size, send))
            .child(decisions(t, model, size, send)),
        PageLoad::Stale { since, cause } => el
            .child(stale_line_in(
                t,
                "governance-stale",
                (*since, cause),
                size,
                l,
            ))
            .child(rules(t, model, size, send))
            .child(decisions(t, model, size, send)),
    };
    el
}
