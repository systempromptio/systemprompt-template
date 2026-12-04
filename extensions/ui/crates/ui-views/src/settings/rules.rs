//! The permission rules section: every rule as a readable row (its allow,
//! ask or deny chip, what it covers and where it is set), a Remove on the
//! rules this app writes (a quiet ghost button, so the repeated action
//! never outweighs the rule), and the editor under the list.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::editor::editor;
use super::layout::row_height;
use super::save::{in_flight, refusal};
use super::strings::{self, Words};
use super::{RuleRow, SaveState, SettingsHost, SettingsIntent, SettingsModel};
use crate::governance::{action_chip, action_word, muted_line, source_words};

fn scope(row: &RuleRow) -> String {
    format!("{} {}", row.rule.permission, row.rule.pattern)
}

const fn source(row: &RuleRow) -> &'static str {
    source_words(row.source)
}

// Why: a rule whose change is in flight stays readable but steps back, so
// the row reads as pending without moving.
const IN_FLIGHT: f32 = 0.6;

// Why: the allow, ask and deny chips hold one width so every rule's scope
// starts at the same edge.
const CHIP_WIDTH: f32 = 64.0;

fn trailing<S: 'static>(
    t: &Tokens,
    (r, l): (&RuleRow, Locale),
    (key, saving): (&str, bool),
    size: SizeClass,
    send: super::Dispatch<S>,
) -> El {
    if !r.editable {
        return typography::meta(t, size, strings::managed(l, r.source))
            .key(format!("{key}-managed"))
            .a11y_hidden();
    }
    let id = r.id.clone();
    ButtonProps::new(format!("{key}-remove"), Words::Remove.text(l))
        .kind(ButtonKind::DangerQuiet)
        .disabled(saving)
        .view(t, move |s: &mut S| {
            send(s, SettingsIntent::RemoveRule(id.clone()));
        })
        .min_h(row_height(t, size))
}

fn rule_row<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    r: &RuleRow,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let key = format!("rule-{}", r.id.as_str());
    let state = &model.saves.get(&key);
    let send = host.send;
    let words = action_word(r.rule.action);
    let mut line = row()
        .key(format!("{key}-line"))
        .w_full()
        .min_h(row_height(t, size))
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .child(row().min_w(CHIP_WIDTH).child(
            action_chip(t, format!("{key}-action"), r.rule.action, words, size).a11y_hidden(),
        ))
        .child(
            col()
                .a11y_hidden()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(
                    row()
                        .key(format!("{key}-scope"))
                        .w_full()
                        .gap(s.xs)
                        .center_y()
                        .child(typography::body_strong(t, size, r.rule.permission.clone()))
                        .child(
                            typography::mono(t, size, r.rule.pattern.clone())
                                .key(format!("{key}-pattern"))
                                .shrink()
                                .min_w(s.none)
                                .truncate(),
                        ),
                )
                .child(typography::meta(t, size, source(r)).key(format!("{key}-source"))),
        )
        .children(in_flight(t, (model, l), &key, state, size));
    line = line.child(trailing(
        t,
        (r, l),
        (&key, *state == SaveState::Saving),
        size,
        send,
    ));
    col()
        .key(key.clone())
        .role("listitem")
        .label(Words::RuleLabel.say(
            l,
            &[
                ("action", words),
                ("scope", &scope(r)),
                ("source", source(r)),
            ],
        ))
        .w_full()
        .px(s.sm)
        .opacity(if *state == SaveState::Saving {
            IN_FLIGHT
        } else {
            1.0
        })
        .child(line)
        .children(refusal((t, l), &key, state, size))
}

pub(super) fn rules<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let list = if model.rules.is_empty() {
        muted_line(t, "rules-empty", Words::NoRules.text(l), size)
    } else {
        let rows = model
            .rules
            .iter()
            .map(|r| rule_row(t, (model, l), r, size, host))
            .collect();
        col()
            .key("rules-list")
            .role("list")
            .label(Words::Rules.text(l))
            .w_full()
            .children(super::layout::divided(t, "rules-list", rows))
    };
    col()
        .key("rules")
        .w_full()
        .gap(s.lg)
        .child(super::layout::card(
            t,
            "rules",
            Some(Words::Rules.text(l)),
            vec![list],
        ))
        .child(super::layout::card(
            t,
            "rule-new",
            Some(Words::AddTitle.text(l)),
            vec![editor(t, (model, l), size, host)],
        ))
}
