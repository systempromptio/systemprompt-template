//! One decision as grouped Compact content, for a host that pushes a
//! decision's own page: the call and its outcome on a card, then every fact
//! the read carries about it, each under its name and wrapped whole.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::governance::{DecisionRow, GovernanceState};
use systemprompt_ui_sections::row::RowRef;

use super::look::{call, mark, outcome_words, when};
use super::words::CardWords as W;
use crate::governance::policy_source;
use crate::governance::strings::source_in;

pub const DECISION_CARD_KEY: &str = "governance-decision-card";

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

fn fact(t: &Tokens, size: SizeClass, key: &str, name: &str, value: &str) -> El {
    col()
        .key(format!("decision-fact-{key}"))
        .label(format!("{name}: {value}"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, name.to_owned()).a11y_hidden())
        .child(
            typography::body(t, size, value.to_owned())
                .key(format!("decision-fact-{key}-value"))
                .wrap()
                .a11y_hidden(),
        )
}

fn facts(t: &Tokens, d: &DecisionRow, (now, size, l): (DateTime<Utc>, SizeClass, Locale)) -> El {
    let age = when(l, d.at, now);
    let source = source_in(l, policy_source(d.source));
    let held = [
        ("subject", W::FactSubject, Some(d.subject.as_str())),
        ("policy", W::FactPolicy, d.policy.as_deref()),
        ("reason", W::FactReason, d.reason.as_deref()),
        ("source", W::FactSource, Some(source)),
        ("when", W::FactWhen, Some(age.as_str())),
        (
            "session",
            W::FactSession,
            d.session.as_ref().map(RowRef::as_str),
        ),
        ("trace", W::FactTrace, d.trace.as_deref()),
    ];
    let rows = held
        .into_iter()
        .filter_map(|(key, name, value)| Some((key, name, value.filter(|v| !v.is_empty())?)))
        .map(|(key, name, value)| fact(t, size, key, name.text(l), value))
        .collect();
    card(t, "governance-decision-facts", call(d), rows)
}

fn head(t: &Tokens, d: &DecisionRow, (size, l): (SizeClass, Locale)) -> El {
    let outcome = outcome_words(d.outcome).text(l);
    card(
        t,
        DECISION_CARD_KEY,
        format!("{outcome}: {}", call(d)),
        vec![
            typography::item_title(t, size, d.tool.clone())
                .key("decision-tool")
                .wrap()
                .a11y_hidden(),
            row().key("decision-outcome").child(mark(
                t,
                "decision-outcome-mark".to_owned(),
                d.outcome,
                l,
                size,
            )),
        ],
    )
}

// Why: the host passes the row its page was pushed for; one the read no
// longer lists says so instead of a blank page.
pub fn decision_cards(
    t: &Tokens,
    state: &GovernanceState,
    at: &RowRef,
    now: DateTime<Utc>,
    size: SizeClass,
) -> Vec<El> {
    let l = state.locale;
    let Some(d) = state.decision(at) else {
        return vec![
            InlineNotice::new("governance-decision-gone", W::Gone.text(l).to_owned())
                .size_class(size)
                .build(t),
        ];
    };
    vec![head(t, d, (size, l)), facts(t, d, (now, size, l))]
}
