//! The permission rules section: every rule as a readable row (its allow,
//! ask or deny chip, what it covers and where it is set), a Remove on the
//! rules this app writes, and the editor under the list.

use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};

use systemprompt_engine::config::Action;

use super::editor::editor;
use super::save::{in_flight, refusal};
use super::{RuleRow, SaveState, SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::{action_word, source_words, touch_height};

const fn tone(action: Action) -> Tone {
    match action {
        Action::Allow => Tone::Success,
        Action::Ask => Tone::Warning,
        Action::Deny => Tone::Danger,
    }
}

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
    r: &RuleRow,
    state: &SaveState,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let key = format!("rule-{}", r.id.as_str());
    let send = host.send;
    let words = action_word(r.rule.action);
    let mut line = row()
        .key(format!("{key}-line"))
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            Badge::new(words)
                .tone(tone(r.rule.action))
                .pill()
                .build(t)
                .key(format!("{key}-action"))
                .a11y_hidden(),
        )
        .child(
            col()
                .a11y_hidden()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(
                    text(scope(r))
                        .key(format!("{key}-scope"))
                        .font(k.ty.ui)
                        .color(k.c.text_base)
                        .truncate(),
                )
                .child(
                    text(source(r))
                        .key(format!("{key}-source"))
                        .font(k.ty.small)
                        .color(k.c.text_muted),
                ),
        )
        .children(in_flight(t, &key, state));
    if r.editable {
        let id = r.id.clone();
        line = line.child(
            ButtonProps::new(format!("{key}-remove"), strings::REMOVE)
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .disabled(*state == SaveState::Saving)
                .view(t, move |s: &mut S| {
                    send(s, SettingsIntent::RemoveRule(id.clone()))
                })
                .min_h(touch_height(t, size)),
        );
    } else {
        line = line.child(
            text(strings::MANAGED)
                .key(format!("{key}-managed"))
                .font(k.ty.small)
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    }
    col()
        .key(key.clone())
        .role("listitem")
        .label(format!("{words}: {}, {}", scope(r), source(r)))
        .w_full()
        .px(s.sm)
        .opacity(if *state == SaveState::Saving {
            IN_FLIGHT
        } else {
            1.0
        })
        .motion(t.motion.control)
        .child(line)
        .children(refusal(t, &key, state))
}

pub(super) fn rules<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let list = if model.rules.is_empty() {
        EmptyState::new("rules-empty", strings::NO_RULES)
            .description(strings::NO_RULES_NEXT)
            .build(t)
    } else {
        col()
            .key("rules-list")
            .role("list")
            .label(strings::RULES)
            .w_full()
            .gap(s.xxs)
            .children(model.rules.iter().map(|r| {
                let state = model.saves.get(&format!("rule-{}", r.id.as_str()));
                rule_row(t, r, &state, size, host)
            }))
    };
    col()
        .key("rules")
        .w_full()
        .gap(s.lg)
        .child(list)
        .child(editor(t, model, size, host))
}
