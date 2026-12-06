//! The state ladder on every control that has one: the forced hover, press
//! and focus looks on radios, checkboxes, tabs, segments, selects and a
//! secondary button, and a data table's selected row. The tree is the rest
//! state's; the look is what the pixel tour reads.

use systemprompt_artifact_wire::Column;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::table::DataTable;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::State;

use crate::story::{Gallery, Story, ignore, page, page_with};

fn labels(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn cancel(t: &Tokens, shown: State, disabled: bool) -> El {
    let props = ButtonProps::new("cancel", "Cancel")
        .kind(ButtonKind::Secondary)
        .shown(shown)
        .disabled(disabled);
    page(t, row().child(props.view(t, ignore)))
}

fn radio(t: &Tokens, shown: State, selected: Option<usize>) -> El {
    let options = vec![
        RadioOption::new("Fast"),
        RadioOption::new("Balanced"),
        RadioOption::new("Thorough"),
    ];
    let props = RadioGroupProps::new("model", "Model", options)
        .selected(selected)
        .option_shown(0, shown);
    page(t, props.view(t, |_: &mut Gallery, _| {}))
}

fn check(t: &Tokens, shown: State, checked: bool) -> El {
    let props = CheckboxProps::new("terms", "Accept the terms", checked).shown(shown);
    page(t, props.view(t, ignore))
}

fn tabs(t: &Tokens, shown: State) -> El {
    let props = TabsProps::new(
        "sections",
        "Settings sections",
        labels(&["General", "Network", "Security"]),
    )
    .selected(1)
    .tab_shown(0, shown);
    page(t, props.view(t, |_: &mut Gallery, _| {}))
}

fn segmented(t: &Tokens, shown: State) -> El {
    let props = SegmentedProps::new("layout", "Layout", labels(&["List", "Grid", "Board"]))
        .selected(Some(1))
        .option_shown(0, shown);
    page(t, props.view(t, |_: &mut Gallery, _| {}))
}

fn select(t: &Tokens, shown: State) -> El {
    let props = SelectProps::new("model", "Model", labels(&["Fast", "Balanced", "Thorough"]))
        .current(Some("Fast".to_owned()))
        .shown(shown);
    let mut layer = Vec::new();
    let events = SelectEvents {
        open: Box::new(|_: &mut Gallery, _| {}),
        choose: Box::new(|_: &mut Gallery, _: &str| {}),
    };
    let el = props.view(t, &mut layer, events);
    page_with(t, el, layer)
}

fn table(t: &Tokens) -> El {
    let columns = vec![
        Column::new("region", "Region", false),
        Column::new("revenue", "Revenue (USD)", true),
    ];
    let rows = [("North", "1200"), ("South", "860"), ("East", "990")]
        .iter()
        .map(|(a, b)| vec![(*a).to_owned(), (*b).to_owned()])
        .collect();
    page(
        t,
        DataTable::new("table", "Revenue by region")
            .columns(columns)
            .rows(rows)
            .selected(Some(1))
            .build(t),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "button/secondary-hover",
        "Button, secondary, hover",
        "cancel",
        "The hover step forced on a secondary button: its solid fill one step up.",
        |t, _| cancel(t, State::Hover, false)
    ),
    story!(
        "button/secondary-pressed",
        "Button, secondary, pressed",
        "cancel",
        "The pressed step forced on a secondary button; still enabled.",
        |t, _| cancel(t, State::Pressed, false)
    ),
    story!(
        "button/secondary-focus",
        "Button, secondary, focus",
        "cancel",
        "The focus ring forced on a secondary button, in the focus border.",
        |t, _| cancel(t, State::Focus, false)
    ),
    story!(
        "button/secondary-disabled",
        "Button, secondary, disabled",
        "cancel",
        "A disabled secondary button: the disabled fill and ink, out of the Tab order.",
        |t, _| cancel(t, State::Rest, true)
    ),
    story!(
        "radio/hover",
        "Radio group, hover",
        "model",
        "The hover step forced on the first, unchecked option: control fill and edge one step up.",
        |t, _| radio(t, State::Hover, Some(1))
    ),
    story!(
        "radio/pressed",
        "Radio group, pressed",
        "model",
        "The pressed step forced on the first, unchecked option.",
        |t, _| radio(t, State::Pressed, Some(1))
    ),
    story!(
        "radio/focus",
        "Radio group, focus",
        "model",
        "The focus ring forced on the first option, checked: accent fill, dot and ring.",
        |t, _| radio(t, State::Focus, Some(0))
    ),
    story!(
        "checkbox/hover",
        "Checkbox, hover",
        "terms",
        "The hover step forced on an unchecked checkbox.",
        |t, _| check(t, State::Hover, false)
    ),
    story!(
        "checkbox/focus",
        "Checkbox, focus",
        "terms",
        "The focus ring forced on a checked checkbox.",
        |t, _| check(t, State::Focus, true)
    ),
    story!(
        "tabs/tab-hover",
        "Tabs, tab hover",
        "sections",
        "The hover step forced on an unselected tab beside the selected one.",
        |t, _| tabs(t, State::Hover)
    ),
    story!(
        "segmented/option-hover",
        "Segmented, option hover",
        "layout",
        "The hover step forced on an unselected segment beside the selected one.",
        |t, _| segmented(t, State::Hover)
    ),
    story!(
        "select/hover",
        "Select, hover",
        "model-trigger",
        "The hover step forced on a closed select.",
        |t, _| select(t, State::Hover)
    ),
    story!(
        "select/focus",
        "Select, focus",
        "model-trigger",
        "The focus ring forced on a closed select.",
        |t, _| select(t, State::Focus)
    ),
    story!(
        "table/selected",
        "Data table, selected",
        "table",
        "A table whose second row is selected: the selection ground under primary text.",
        |t, _| table(t)
    ),
];
