//! The rule editor: the permission, the pattern and the action, with
//! validation that says what is wrong and how to fix it, tied to the field
//! it is about. Add is the one submit: a rule is written whole.

use systemprompt_models::session::rules::Action;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::choice::{Choices, choices};
use super::save::{in_flight, refusal};
use super::strings::{self, Words};
use super::{RuleDraft, RuleRow, SettingsHost, SettingsIntent, SettingsModel};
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

// Why: a permission and a pattern are short; the whole form (fields and
// Add) stops at one reading width, so Add sits on the fields' trailing edge
// at every window size.
const FIELD_MEASURE: f32 = 480.0;

#[must_use]
pub fn validate(draft: &RuleDraft, rules: &[RuleRow]) -> DraftErrors {
    validate_in(draft, rules, Locale::En)
}

// Why: the errors in the page's language; `validate` says them in English.
pub(super) fn validate_in(draft: &RuleDraft, rules: &[RuleRow], l: Locale) -> DraftErrors {
    let permission = draft.permission.text.trim();
    let pattern = draft.pattern.text.trim();
    let mut errors = DraftErrors::default();
    if permission.is_empty() {
        errors.permission = Some(Words::PermissionEmpty.text(l).to_owned());
    } else if permission.chars().any(char::is_whitespace) {
        errors.permission = Some(Words::PermissionSpaces.text(l).to_owned());
    }
    if pattern.is_empty() {
        errors.pattern = Some(Words::PatternEmpty.text(l).to_owned());
    } else if rules
        .iter()
        .any(|row| row.rule.permission == permission && row.rule.pattern == pattern)
    {
        errors.pattern = Some(strings::duplicate(l, permission, pattern));
    }
    errors
}

pub(super) fn editor<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let errors = if model.draft.tried {
        validate_in(model.draft, model.rules, l)
    } else {
        DraftErrors::default()
    };
    let permission = TextFieldProps::new("rule-permission", Words::Permission.text(l))
        .hint(Words::PermissionHint.text(l))
        .error(errors.permission)
        .view(t, &model.draft.permission, host.permission);
    let pattern = TextFieldProps::new("rule-pattern", Words::Pattern.text(l))
        .hint(Words::PatternHint.text(l))
        .error(errors.pattern)
        .view(t, &model.draft.pattern, host.pattern);
    let action = choices(
        t,
        Choices {
            key: "rule-action",
            label: Words::Action.text(l),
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
    let add = ButtonProps::new("rule-add", Words::Add.text(l))
        .kind(ButtonKind::Primary)
        .busy(saving == super::SaveState::Saving)
        .view(t, move |state: &mut S| send(state, SettingsIntent::AddRule))
        .min_h(touch_height(t, size));
    // Why: the card already carries the form's title; Add sits at its
    // intrinsic width on the trailing edge, as a dialog's commit does.
    let actions = row()
        .key("rule-editor-actions")
        .w_full()
        .pt(s.xs)
        .center_y()
        .child(row().grow(1.0))
        .child(add);
    let mut el = col()
        .key("rule-editor")
        .role("form")
        .label(Words::AddTitle.text(l))
        .w_full()
        .max_w(FIELD_MEASURE)
        .gap(s.md)
        .child(permission)
        .child(pattern)
        .child(action)
        .child(actions);
    el = el.children(in_flight(t, (model, l), "rule-add", &saving, size));
    el.children(refusal((t, l), "rule-add", &saving, size))
}
