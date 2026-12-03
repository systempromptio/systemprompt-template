//! The zone a schedule reads its hours in, searched over every IANA zone;
//! a one-time routine's moment in the kit's date-time input; and the next
//! five runs previewed in the chosen zone.

use chrono::{Datelike, NaiveDateTime};
use systemprompt_ui_components::date_time::DateTimeInput;
use systemprompt_ui_components::locale::{Catalogue, Locale, Month, date};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;
use systemprompt_ui_components::zone_picker::ZonePicker;

use super::{say, section};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::schedule::{on_the_hour, upcoming};
use crate::scheduled::form::words::RoutineFormWords as W;

// Why: how many runs ahead the preview shows.
const PREVIEW: usize = 5;

fn choose<S: RoutineFormHost>(s: &mut S, zone: &str) {
    dispatch(s, I::SetZone(zone.to_owned()));
}

pub(super) fn zone<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    ZonePicker::new(
        "routine-zone",
        say(form.locale, W::Zone),
        |s: &mut S| &mut s.routine_form().zone_picker,
        choose::<S>,
    )
    .zones(&form.zones, &form.zone)
    .locale(form.locale)
    .size_class(size)
    .disabled(form.saving)
    .build(t, &form.zone_picker)
}

pub(super) fn once<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    DateTimeInput::new(
        "routine-once",
        say(form.locale, W::OnceAt),
        |s: &mut S| &mut s.routine_form().once,
        |s: &mut S| &mut s.routine_form().once.picker,
        choose::<S>,
    )
    .zones(&form.zones)
    .bounds(Some(form.now), None)
    .locale(form.locale)
    .size_class(size)
    .disabled(form.saving)
    .build(t, &form.once)
}

// Why: a wall time in the person's language: the date, then the time.
fn spoken(locale: Locale, at: NaiveDateTime) -> String {
    let day = Month::from_number(at.month() as u8).map_or_else(
        || at.format("%Y-%m-%d").to_string(),
        |month| date(locale, at.year(), month, at.day() as u8),
    );
    let time = at.format("%H:%M").to_string();
    W::NextAt.say(locale, &[("date", &day), ("time", &time)])
}

pub(super) fn preview(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    let cron = form.cron_text().unwrap_or_default();
    let runs = upcoming(&cron, &form.zone, form.now, PREVIEW);
    let mut list = col()
        .key("routine-next-list")
        .role("list")
        .label(say(l, W::Next))
        .gap(t.layout.space.xs);
    if runs.is_empty() {
        list =
            list.child(typography::caption(t, size, say(l, W::NextNone)).key("routine-next-none"));
    }
    for (i, at) in runs.iter().enumerate() {
        let words = spoken(l, *at);
        list = list.child(
            typography::body(t, size, words.clone())
                .key(format!("routine-next-{i}"))
                .role("listitem")
                .label(words),
        );
    }
    let mut part = section(t, "next", say(l, W::Next), size).child(list);
    // Why: a cron with runs to preview is one `cron_fault` passed.
    if !runs.is_empty() && on_the_hour(&cron) {
        part = part.child(typography::caption(t, size, say(l, W::Late)).key("routine-late"));
    }
    part
}
