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
// the prefs hold, the preference a pick sends, and the save state under it
// by the pref's key.
pub(super) struct Segment<'a, V> {
    pub key: &'a str,
    pub label: &'a str,
    pub values: &'a [V],
    pub current: V,
    pub words: fn(V) -> (&'static str, &'static str),
    pub pref: fn(V) -> Pref,
}

pub(super) fn segmented<S: 'static, V: Copy + PartialEq>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    spec: Segment<'_, V>,
) -> El {
    let Segment {
        key,
        label,
        values,
        current,
        words,
        pref,
    } = spec;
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

// Why: a switch's words, whether it is on, and the preference a flip sends.
type Toggle<'a> = ((&'a str, &'a str), bool, fn(bool) -> Pref);

fn switch<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    (words, on, pref): Toggle<'_>,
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
        Segment {
            key: "tabs",
            label: strings::TABS,
            values: &TABS[..],
            current: l.tabs,
            words: strings::tabs,
            pref: Pref::Tabs,
        },
    );
    let width = segmented(
        t,
        model,
        access,
        size,
        Segment {
            key: "timeline",
            label: strings::TIMELINE,
            values: &WIDTHS[..],
            current: l.timeline,
            words: strings::timeline,
            pref: Pref::Timeline,
        },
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
    let mut rows = vec![
        switch(
            t,
            model,
            access,
            size,
            (
                strings::COLLAPSE_LONG,
                l.collapse_long_messages,
                Pref::CollapseLong,
            ),
        ),
        switch(
            t,
            model,
            access,
            size,
            (strings::WRAP_CODE, l.wrap_code, Pref::WrapCode),
        ),
        switch(
            t,
            model,
            access,
            size,
            (strings::SHOW_AGENT, l.show_agent, Pref::ShowAgent),
        ),
    ];
    if access.offers("follow-up") {
        rows.push(segmented(
            t,
            model,
            access,
            size,
            Segment {
                key: "follow-up",
                label: strings::FOLLOW_UP,
                values: &FOLLOW_UPS[..],
                current: access.prefs.follow_up,
                words: strings::follow_up,
                pref: Pref::FollowUp,
            },
        ));
    }
    group(t, "conversation", strings::GROUP_CONVERSATION, size, rows)
}
