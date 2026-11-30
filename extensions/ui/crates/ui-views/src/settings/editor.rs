//! The rule editor: the permission, the pattern and the action, with
//! validation that says what is wrong and how to fix it, tied to the field
//! it is about. Add is the one submit: a rule is written whole.

use systemprompt_screens::config::Action;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::choice::{Choices, choices};
use super::save::{in_flight, refusal};
use super::{RuleDraft, RuleRow, SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::{action_word, touch_height};

/// What is wrong with a draft, field by field.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DraftErrors {
    pub permission: Option<String>,
    pub pattern: Option<String>,
}

impl DraftErrors {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.permission.is_none() && self.pattern.is_none()
    }
}

const ACTIONS: [Action; 3] = [Action::Allow, Action::Ask, Action::Deny];

#[must_use]
pub fn validate(draft: &RuleDraft, rules: &[RuleRow]) -> DraftErrors {
    let permission = draft.permission.text.trim();
    let pattern = draft.pattern.text.trim();
    let mut errors = DraftErrors::default();
    if permission.is_empty() {
        errors.permission = Some(strings::PERMISSION_EMPTY.to_owned());
    } else if permission.chars().any(char::is_whitespace) {
        errors.permission = Some(strings::PERMISSION_SPACES.to_owned());
    }
    if pattern.is_empty() {
        errors.pattern = Some(strings::PATTERN_EMPTY.to_owned());
    } else if rules
        .iter()
        .any(|row| row.rule.permission == permission && row.rule.pattern == pattern)
    {
        errors.pattern = Some(strings::duplicate(permission, pattern));
    }
    errors
}

pub(super) fn editor<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let errors = if model.draft.tried {
        validate(model.draft, model.rules)
    } else {
        DraftErrors::default()
    };
    let permission = TextFieldProps::new("rule-permission", strings::PERMISSION)
        .hint(strings::PERMISSION_HINT)
        .error(errors.permission)
        .view(t, &model.draft.permission, host.permission);
    let pattern = TextFieldProps::new("rule-pattern", strings::PATTERN)
        .hint(strings::PATTERN_HINT)
        .error(errors.pattern)
        .view(t, &model.draft.pattern, host.pattern);
    let action = choices(
        t,
        Choices {
            key: "rule-action",
            label: strings::ACTION,
            options: ACTIONS
                .iter()
                .map(|a| {
                    (
                        action_word(*a).to_owned(),
                        SettingsIntent::SetDraftAction(*a),
                    )
                })
                .collect(),
            selected: ACTIONS.iter().position(|a| *a == model.draft.action),
        },
        size,
        send,
    );
    let saving = model.saves.get("rule-add");
    let add = ButtonProps::new("rule-add", strings::ADD)
        .kind(ButtonKind::Primary)
        .busy(saving == super::SaveState::Saving)
        .view(t, move |state: &mut S| send(state, SettingsIntent::AddRule))
        .min_h(touch_height(t, size));
    let mut el = col()
        .key("rule-editor")
        .role("form")
        .label(strings::ADD_TITLE)
        .w_full()
        .gap(s.sm)
        .child(SectionHeader::new("rule-editor-title", strings::ADD_TITLE).build(t))
        .child(permission)
        .child(pattern)
        .child(action)
        .child(add);
    el = el.children(in_flight(t, model, "rule-add", &saving, size));
    el.children(refusal(t, "rule-add", &saving, size))
}
