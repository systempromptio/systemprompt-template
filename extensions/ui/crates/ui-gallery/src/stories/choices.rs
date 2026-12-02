//! Switches, selects, radio groups, tabs and segmented controls.

use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el};

use crate::story::{Gallery, Story, ignore, page, page_with};

fn switch(t: &Tokens, props: &SwitchProps) -> El {
    page(t, props.view(t, ignore))
}

fn sync(on: bool) -> SwitchProps {
    SwitchProps::new("sync", "Sync sessions", on)
}

fn labels(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
fn select(t: &Tokens, props: SelectProps) -> El {
    let mut layer = Vec::new();
    let events = SelectEvents {
        open: Box::new(|_: &mut Gallery, _| {}),
        choose: Box::new(|_: &mut Gallery, _: &str| {}),
    };
    let el = props.view(t, &mut layer, events);
    page_with(t, el, layer)
}

fn model() -> SelectProps {
    SelectProps::new("model", "Model", labels(&["Fast", "Balanced", "Thorough"]))
        .current(Some("Fast".to_owned()))
}

fn options(with_disabled: bool) -> Vec<RadioOption> {
    vec![
        RadioOption::new("Fast"),
        RadioOption::new("Balanced").description("The default"),
        RadioOption::new("Thorough").disabled(with_disabled),
    ]
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
fn radio(t: &Tokens, props: RadioGroupProps) -> El {
    page(t, props.view(t, |_: &mut Gallery, _| {}))
}

fn tabs(t: &Tokens, props: TabsProps) -> El {
    page(
        t,
        col()
            .gap(t.layout.space.sm)
            .child(props.panel("panel").view(t, |_: &mut Gallery, _| {}))
            .child(el().key("panel").role("tabpanel").label("Network settings")),
    )
}

fn sections() -> TabsProps {
    TabsProps::new(
        "sections",
        "Settings sections",
        labels(&["General", "Network", "Security"]),
    )
    .selected(1)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
fn segmented(t: &Tokens, props: SegmentedProps) -> El {
    page(t, props.view(t, |_: &mut Gallery, _| {}))
}

fn layout() -> SegmentedProps {
    SegmentedProps::new("layout", "Layout", labels(&["List", "Grid", "Board"]))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "switch/off",
        "Switch",
        "sync",
        "A switch that is off says unchecked.",
        |t, _| switch(t, &sync(false))
    ),
    story!(
        "switch/on",
        "Switch, on",
        "sync",
        "A switch that is on says checked.",
        |t, _| switch(t, &sync(true))
    ),
    story!(
        "switch/disabled",
        "Switch, disabled",
        "managed",
        "A switch held by policy: on, disabled, out of the Tab order.",
        |t, _| switch(
            t,
            &SwitchProps::new("managed", "Managed by policy", true).disabled(true)
        )
    ),
    story!(
        "switch/small",
        "Switch, small",
        "sync",
        "The small size: the same switch, smaller.",
        |t, _| switch(t, &sync(true).size(ButtonSize::Small))
    ),
    story!(
        "switch/large",
        "Switch, large",
        "sync",
        "The large size: the same switch, larger.",
        |t, _| switch(t, &sync(true).size(ButtonSize::Large))
    ),
    story!(
        "select/value",
        "Select",
        "model-trigger",
        "A closed select showing its current value; collapsed.",
        |t, _| select(t, model())
    ),
    story!(
        "select/placeholder",
        "Select, placeholder",
        "model-trigger",
        "A closed select with no value shows its placeholder.",
        |t, _| select(t, model().current(None).placeholder("Choose a model"))
    ),
    story!(
        "select/open",
        "Select, open",
        "model-trigger",
        "An open select lists its options over the page; expanded.",
        |t, _| select(t, model().open(true))
    ),
    story!(
        "select/invalid",
        "Select, invalid",
        "model-trigger",
        "A select whose value is refused says invalid.",
        |t, _| select(
            t,
            model()
                .current(None)
                .placeholder("Choose a model")
                .invalid(true)
        )
    ),
    story!(
        "select/disabled",
        "Select, disabled",
        "model-trigger",
        "A disabled select keeps its value, says disabled and takes no focus.",
        |t, _| select(t, model().disabled(true))
    ),
    story!(
        "radio/none",
        "Radio group",
        "model",
        "A radio group with nothing chosen: every option unchecked.",
        |t, _| radio(t, RadioGroupProps::new("model", "Model", options(false)))
    ),
    story!(
        "radio/selected",
        "Radio group, selected",
        "model",
        "The second option chosen: it alone is checked.",
        |t, _| radio(
            t,
            RadioGroupProps::new("model", "Model", options(false)).selected(Some(1))
        )
    ),
    story!(
        "radio/option-disabled",
        "Radio group, option disabled",
        "model",
        "One option disabled; the others stay enabled.",
        |t, _| radio(
            t,
            RadioGroupProps::new("model", "Model", options(true)).selected(Some(0))
        )
    ),
    story!(
        "radio/group-disabled",
        "Radio group, disabled",
        "model",
        "The whole group disabled.",
        |t, _| radio(
            t,
            RadioGroupProps::new("model", "Model", options(false))
                .selected(Some(1))
                .disabled(true)
        )
    ),
    story!(
        "radio/invalid",
        "Radio group, invalid",
        "model",
        "A required group left empty says invalid.",
        |t, _| radio(
            t,
            RadioGroupProps::new("model", "Model", options(false))
                .description("Pick one to continue")
                .invalid(true)
        )
    ),
    story!(
        "tabs/selected",
        "Tabs",
        "sections",
        "A tab list with its second tab selected, controlling a panel.",
        |t, _| tabs(t, sections())
    ),
    story!(
        "tabs/tab-disabled",
        "Tabs, tab disabled",
        "sections",
        "A tab list whose third tab is disabled.",
        |t, _| tabs(t, sections().disabled_tab(2))
    ),
    story!(
        "segmented/none",
        "Segmented",
        "layout",
        "A segmented control with nothing chosen.",
        |t, _| segmented(t, layout())
    ),
    story!(
        "segmented/selected",
        "Segmented, selected",
        "layout",
        "A segmented control with its second option chosen.",
        |t, _| segmented(t, layout().selected(Some(1)))
    ),
    story!(
        "segmented/option-disabled",
        "Segmented, option disabled",
        "layout",
        "A segmented control with one option disabled.",
        |t, _| segmented(t, layout().selected(Some(0)).disabled_option(2))
    ),
];
