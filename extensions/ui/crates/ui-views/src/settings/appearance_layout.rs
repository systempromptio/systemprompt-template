//! The layout and conversation groups of the appearance section: where
//! the tabs sit, how wide the conversation runs, which parts of a message
//! show, and what a follow-up does while a run is going.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::appearance::{control, group};
use super::choice::{Choices, described};
use super::prefs::{FollowUp, Pref, PrefsAccess};
use super::{SettingsModel, strings};
use crate::frame::{TabLayout, TimelineWidth};

const TABS: [TabLayout; 2] = [TabLayout::TopTabs, TabLayout::SideTabs];
const WIDTHS: [TimelineWidth; 3] = [
    TimelineWidth::Focused,
    TimelineWidth::Comfortable,
    TimelineWidth::Wide,
];
const FOLLOW_UPS: [FollowUp; 2] = [FollowUp::Queue, FollowUp::Steer];

// Why: one segmented preference: the options' words and lines, the pick
// the prefs hold, and the save state under it by the pref's key.
pub(super) fn segmented<S: 'static, V: Copy + PartialEq>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    spec: (&str, &str, &[V], V),
    words: fn(V) -> (&'static str, &'static str),
    pref: fn(V) -> Pref,
) -> El {
    let (key, label, values, current) = spec;
    let about: Vec<&'static str> = values.iter().map(|v| words(*v).1).collect();
    let set = described(
        t,
        Choices {
            key,
            label,
            options: values
                .iter()
                .map(|v| (words(*v).0.to_owned(), pref(*v)))
                .collect(),
            selected: values.iter().position(|v| *v == current),
        },
        &about,
        size,
        access.set,
    );
    control(t, key, set, model, size)
}

fn switch<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    words: (&str, &str),
    on: bool,
    pref: fn(bool) -> Pref,
) -> El {
    let set = access.set;
    let next = pref(!on);
    let key = next.key();
    let el = SwitchProps::new(key, words.0, on)
        .description(words.1)
        .view(t, move |st: &mut S| set(st, next.clone()));
    control(t, key, el, model, size)
}

pub(super) fn layout<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
    let l = access.prefs.layout;
    let tabs = segmented(
        t,
        model,
        access,
        size,
        ("tabs", strings::TABS, &TABS[..], l.tabs),
        strings::tabs,
        Pref::Tabs,
    );
    let width = segmented(
        t,
        model,
        access,
        size,
        ("timeline", strings::TIMELINE, &WIDTHS[..], l.timeline),
        strings::timeline,
        Pref::Timeline,
    );
    group(t, "layout", strings::GROUP_LAYOUT, size, vec![tabs, width])
}

pub(super) fn conversation<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
    let l = access.prefs.layout;
    let rows = vec![
        switch(
            t,
            model,
            access,
            size,
            strings::COLLAPSE_LONG,
            l.collapse_long_messages,
            Pref::CollapseLong,
        ),
        switch(
            t,
            model,
            access,
            size,
            strings::WRAP_CODE,
            l.wrap_code,
            Pref::WrapCode,
        ),
        switch(
            t,
            model,
            access,
            size,
            strings::SHOW_AGENT,
            l.show_agent,
            Pref::ShowAgent,
        ),
        segmented(
            t,
            model,
            access,
            size,
            (
                "follow-up",
                strings::FOLLOW_UP,
                &FOLLOW_UPS[..],
                access.prefs.follow_up,
            ),
            strings::follow_up,
            Pref::FollowUp,
        ),
    ];
    group(t, "conversation", strings::GROUP_CONVERSATION, size, rows)
}
