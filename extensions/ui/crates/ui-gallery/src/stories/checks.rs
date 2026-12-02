//! Checkboxes: unchecked, checked, mixed, disabled and with a description.

use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Story, ignore, page};

fn check(t: &Tokens, props: &CheckboxProps) -> El {
    page(t, props.view(t, ignore))
}

pub const STORIES: &[Story] = &[
    story!(
        "checkbox/unchecked",
        "Checkbox",
        "terms",
        "An unchecked checkbox says unchecked.",
        |t, _| check(t, &CheckboxProps::new("terms", "Accept the terms", false))
    ),
    story!(
        "checkbox/checked",
        "Checkbox, checked",
        "terms",
        "A checked checkbox says checked.",
        |t, _| check(t, &CheckboxProps::new("terms", "Accept the terms", true))
    ),
    story!(
        "checkbox/mixed",
        "Checkbox, mixed",
        "all",
        "A parent checkbox over a partial selection says mixed.",
        |t, _| check(
            t,
            &CheckboxProps::new("all", "All projects", false).mixed(true)
        )
    ),
    story!(
        "checkbox/disabled",
        "Checkbox, disabled",
        "locked",
        "A disabled checked checkbox keeps its value and says disabled.",
        |t, _| check(
            t,
            &CheckboxProps::new("locked", "Locked", true).disabled(true)
        )
    ),
    story!(
        "checkbox/description",
        "Checkbox, description",
        "terms",
        "A checkbox with a description line under its label.",
        |t, _| check(
            t,
            &CheckboxProps::new("terms", "Accept the terms", false)
                .description("Required to continue")
        )
    ),
];
