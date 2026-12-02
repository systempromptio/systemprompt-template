//! The permission rules section: every rule as a readable row (its allow,
//! ask or deny chip, what it covers and where it is set), a Remove on the
//! rules this app writes, and the editor under the list.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::editor::editor;
use super::save::{in_flight, refusal};
use super::strings::{self, Words};
use super::{RuleRow, SaveState, SettingsHost, SettingsIntent, SettingsModel};
use crate::governance::{
    action_chip, action_word, icon_hit, icon_size, muted_line, source_words, touch_height,
};

fn scope(row: &RuleRow) -> String {
    format!("{} {}", row.rule.permission, row.rule.pattern)
}

const fn source(row: &RuleRow) -> &'static str {
    source_words(row.source)
}

// Why: a rule whose change is in flight stays readable but steps back, so
// the row reads as pending without moving.
const IN_FLIGHT: f32 = 0.6;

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
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(action_chip(t, format!("{key}-action"), r.rule.action, words, size).a11y_hidden())
        .child(
            col()
                .a11y_hidden()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(
                    typography::body(t, size, scope(r))
                        .key(format!("{key}-scope"))
                        .truncate(),
                )
                .child(typography::meta(t, size, source(r)).key(format!("{key}-source"))),
        )
        .children(in_flight(t, (model, l), &key, state, size));
    if r.editable {
        let id = r.id.clone();
        line = line.child(
            IconButtonProps::new(
                format!("{key}-remove"),
                &glyphs::CLOSE,
                Words::Remove.text(l),
            )
            .kind(IconButtonKind::Muted)
            .size(icon_size(size))
            .disabled(*state == SaveState::Saving)
            .view(t, move |s: &mut S| {
                send(s, SettingsIntent::RemoveRule(id.clone()));
            })
            .min_w(icon_hit(t, size))
            .min_h(icon_hit(t, size)),
        );
    } else {
        line = line.child(
            typography::meta(t, size, strings::managed(l, r.source))
                .key(format!("{key}-managed"))
                .a11y_hidden(),
        );
    }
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
