//! Text fields and checkboxes.

use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::theme::rune_kit::State;

use crate::story::{Gallery, Story, ignore, page};

#[derive(Clone, Copy)]
enum Value {
    Empty,
    Filled,
    Typing,
}

fn field(t: &Tokens, props: &TextFieldProps, g: &Gallery, value: Value) -> El {
    let el = match value {
        Value::Empty => props.view(t, &g.empty, |s: &mut Gallery| &mut s.empty),
        Value::Filled => props.view(t, &g.filled, |s: &mut Gallery| &mut s.filled),
        Value::Typing => props.view(t, &g.typing, |s: &mut Gallery| &mut s.typing),
    };
    page(t, el)
}

fn name() -> TextFieldProps {
    TextFieldProps::new("name", "Display name")
}

fn check(t: &Tokens, props: &CheckboxProps) -> El {
    page(t, props.view(t, ignore))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "text-field/default",
        "Text field",
        "name",
        "An empty labelled field with a placeholder.",
        |t, g| field(t, &name().placeholder("Your name"), g, Value::Empty)
    ),
    story!(
        "text-field/hint",
        "Text field, hint",
        "name",
        "A filled field with a hint under it; the hint is not an error.",
        |t, g| field(t, &name().hint("Shown to your team"), g, Value::Filled)
    ),
    story!(
        "text-field/invalid",
        "Text field, invalid",
        "email",
        "A field with an error says invalid and shows the message.",
        |t, g| field(
            t,
            &TextFieldProps::new("email", "Email")
                .error(Some("Enter a full email address".to_owned())),
            g,
            Value::Typing
        )
    ),
    story!(
        "text-field/disabled",
        "Text field, disabled",
        "name",
        "A disabled field says so and takes no focus.",
        |t, g| field(t, &name().disabled(true), g, Value::Filled)
    ),
    story!(
        "text-field/hover",
        "Text field, hover",
        "name",
        "The hover look forced on a filled field; the tree is the rest state's.",
        |t, g| field(t, &name().shown(State::Hover), g, Value::Filled)
    ),
    story!(
        "text-field/labelless",
        "Text field, labelless",
        "name",
        "A field with no visible label keeps its name for readers.",
        |t, g| field(
            t,
            &name().labelless().placeholder("Your name"),
            g,
            Value::Empty
        )
    ),
    story!(
        "text-field/focused",
        "Text field, focused",
        "name",
        "The focus ring forced on a filled field.",
        |t, g| field(t, &name().shown(State::Focus), g, Value::Filled)
    ),
    story!(
        "text-field/typing",
        "Text field, typing",
        "email",
        "A field holding real keyboard focus with text being typed.",
        1,
        |t, g| field(t, &TextFieldProps::new("email", "Email"), g, Value::Typing)
    ),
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
