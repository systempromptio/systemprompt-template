//! The layout and conversation groups of the appearance section: how wide
//! the conversation runs, which parts of a message
//! show, and what a follow-up does while a run is going.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::SettingsModel;
use super::appearance::{control, group};
use super::choice::{Choices, bare, described};
use super::prefs::{FollowUp, Pref, PrefsAccess};
use super::strings::{LookWords, look};
use crate::frame::TimelineWidth;

const WIDTHS: [TimelineWidth; 3] = [
    TimelineWidth::Focused,
    TimelineWidth::Comfortable,
    TimelineWidth::Wide,
];
const FOLLOW_UPS: [FollowUp; 2] = [FollowUp::Queue, FollowUp::Steer];

// Why: one segmented preference: the options' words and lines, the pick
// the prefs hold, the preference a pick sends, and the save state under it
// by the pref's key.
#[derive(Clone, Copy)]
pub(super) struct Segment<'a, V> {
    pub key: &'a str,
    pub label: &'a str,
    pub values: &'a [V],
    pub current: V,
    pub words: fn(Locale, V) -> (String, &'static str),
    pub pref: fn(V) -> Pref,
}

pub(super) fn segmented<S: 'static, V: Copy + PartialEq>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    spec: Segment<'_, V>,
) -> El {
    segmented_as(t, model, access, size, (spec, true))
}

// Why: `shown` false where the preference is the card's one setting, so
// the card's title is its only heading.
fn segmented_as<S: 'static, V: Copy + PartialEq>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    (spec, shown): (Segment<'_, V>, bool),
) -> El {
    let Segment {
        key,
        label,
        values,
        current,
        words,
        pref,
    } = spec;
    let about: Vec<&'static str> = values.iter().map(|v| words(l, *v).1).collect();
    let set = Choices {
        key,
        label,
        options: values.iter().map(|v| (words(l, *v).0, pref(*v))).collect(),
        selected: values.iter().position(|v| *v == current),
    };
    let set = if shown {
        described(t, set, &about, size, access.set)
    } else {
        bare(t, set, &about, size, access.set)
    };
    control(t, key, set, (model, l), size)
}

// Why: a switch's words, whether it is on, and the preference a flip sends.
type Toggle<'a> = ((&'a str, &'a str), bool, fn(bool) -> Pref);

fn switch<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
    (words, on, pref): Toggle<'_>,
) -> El {
    let set = access.set;
    let next = pref(!on);
    let key = next.key();
    let el =
        SwitchProps::new(key, words.0, on)
            .description(words.1)
            .row(t, size, move |st: &mut S| set(st, next.clone()));
    control(t, key, el, model, size)
}

pub(super) fn layout<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
    let (lang, l) = (model.1, access.prefs.layout);
    let width = segmented_as(
        t,
        model,
        access,
        size,
        (
            Segment {
                key: "timeline",
                label: LookWords::Timeline.text(lang),
                values: &WIDTHS[..],
                current: l.timeline,
                words: look::timeline,
                pref: Pref::Timeline,
            },
            false,
        ),
    );
    group(
        t,
        "layout",
        LookWords::GroupLayout.text(lang),
        size,
        vec![width],
    )
}

pub(super) fn conversation<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
    let (lang, l) = (model.1, access.prefs.layout);
    let said = |words: LookWords, about: LookWords| (words.text(lang), about.text(lang));
    let mut rows = vec![
        switch(
            t,
            model,
            access,
            size,
            (
                said(LookWords::CollapseLong, LookWords::CollapseLongAbout),
                l.collapse_long_messages,
                Pref::CollapseLong,
            ),
        ),
        switch(
            t,
            model,
            access,
            size,
            (
                said(LookWords::WrapCode, LookWords::WrapCodeAbout),
                l.wrap_code,
                Pref::WrapCode,
            ),
        ),
        switch(
            t,
            model,
            access,
            size,
            (
                said(LookWords::ShowAgent, LookWords::ShowAgentAbout),
                l.show_agent,
                Pref::ShowAgent,
            ),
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
                label: LookWords::FollowUp.text(lang),
                values: &FOLLOW_UPS[..],
                current: access.prefs.follow_up,
                words: look::follow_up,
                pref: Pref::FollowUp,
            },
        ));
    }
    group(
        t,
        "conversation",
        LookWords::GroupConversation.text(lang),
        size,
        rows,
    )
}
