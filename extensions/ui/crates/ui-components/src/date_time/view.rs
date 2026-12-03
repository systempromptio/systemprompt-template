//! A date-time input drawn: year, month, day, hour and minute as segments
//! the keyboard edits (Up and Down step, digits type), the zone picker
//! under them, the value said in the app's language, and the problem when
//! the time falls in a DST gap or outside its bounds.

use chrono::{DateTime, Datelike, NaiveDateTime, Utc};

use super::strings::DateWords;
use super::{DateProblem, DateSegment, check, clamp, set, step, zone};
use crate::locale::{Catalogue, Locale, Month, date};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Key, KeyEvent, col, row, text};
use crate::typography::caption;
use crate::zone_picker::{ZonePicker, ZoneState};

/// The caller's record of an input: the wall-clock value, its zone, the
/// digits typed into a segment so far and the zone picker's search.
#[derive(Debug, Clone, Default)]
pub struct DateTimeState {
    pub wall: NaiveDateTime,
    pub zone: String,
    pub typed: Option<(DateSegment, String)>,
    pub picker: ZoneState,
}

impl DateTimeState {
    pub fn new(wall: NaiveDateTime, zone: impl Into<String>) -> Self {
        Self {
            wall,
            zone: zone.into(),
            typed: None,
            picker: ZoneState::default(),
        }
    }
}

/// A keyboard-editable date, time and zone between optional bounds.
pub struct DateTimeInput<'a, S> {
    key: String,
    label: String,
    zones: &'a [&'a str],
    min: Option<DateTime<Utc>>,
    max: Option<DateTime<Utc>>,
    locale: Locale,
    class: SizeClass,
    disabled: bool,
    access: fn(&mut S) -> &mut DateTimeState,
    picker: fn(&mut S) -> &mut ZoneState,
    choose: fn(&mut S, &str),
}

impl<'a, S: 'static> DateTimeInput<'a, S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        access: fn(&mut S) -> &mut DateTimeState,
        picker: fn(&mut S) -> &mut ZoneState,
        choose: fn(&mut S, &str),
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            zones: &[],
            min: None,
            max: None,
            locale: Locale::En,
            class: SizeClass::Regular,
            disabled: false,
            access,
            picker,
            choose,
        }
    }

    #[must_use]
    pub const fn zones(mut self, zones: &'a [&'a str]) -> Self {
        self.zones = zones;
        self
    }

    #[must_use]
    pub const fn bounds(mut self, min: Option<DateTime<Utc>>, max: Option<DateTime<Utc>>) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Tokens, state: &DateTimeState) -> El {
        let problem = check(state.wall, &state.zone, self.min, self.max).err();
        let mut segments = row()
            .key(format!("{}-segments", self.key))
            .gap(t.layout.space.xs);
        for segment in DateSegment::ALL {
            segments = segments.child(self.segment(t, state, segment, problem.is_some()));
        }
        let picker = ZonePicker::new(
            format!("{}-zone", self.key),
            DateWords::Zone.text(self.locale),
            self.picker,
            self.choose,
        )
        .zones(self.zones, &state.zone)
        .locale(self.locale)
        .size_class(self.class)
        .disabled(self.disabled)
        .build(t, &state.picker);
        let mut group = col()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .invalid(problem.is_some())
            .w_full()
            .gap(t.layout.space.xs)
            .child(segments)
            .child(
                caption(t, self.class, said(self.locale, state.wall, &state.zone))
                    .key(format!("{}-said", self.key)),
            )
            .child(picker);
        if let Some(problem) = problem {
            let line = explain(self.locale, problem, state.wall, &state.zone);
            group = group.child(
                caption(t, self.class, line)
                    .key(format!("{}-problem", self.key))
                    .color(t.kit.c.danger.fg)
                    .role("alert"),
            );
        }
        group
    }

    fn segment(
        &self,
        t: &Tokens,
        state: &DateTimeState,
        segment: DateSegment,
        invalid: bool,
    ) -> El {
        let value = segment.value(state.wall);
        let shown = match &state.typed {
            Some((at, digits)) if *at == segment => digits.clone(),
            _ => format!("{value:0width$}", width = segment.digits()),
        };
        let (access, min, max) = (self.access, self.min, self.max);
        let l = &t.layout;
        let mut cell = row()
            .key(format!("{}-{}", self.key, name(segment)))
            .role("spinbutton")
            .label(word(segment).text(self.locale))
            .a11y_value(shown.clone())
            .invalid(invalid)
            .disabled(self.disabled)
            .fill(crate::text_field::fill(t))
            .radius(l.control_radius)
            .padding(l.space.xs)
            .child(text(shown).a11y_hidden());
        if !self.disabled {
            cell = cell
                .focusable(true)
                .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                    edit(access(s), segment, ev, (min, max))
                });
        }
        crate::focus::ring(t, cell)
    }
}

fn edit(
    st: &mut DateTimeState,
    segment: DateSegment,
    ev: &KeyEvent,
    (min, max): (Option<DateTime<Utc>>, Option<DateTime<Utc>>),
) -> bool {
    let held =
        |st: &DateTimeState, wall| zone(&st.zone).map_or(wall, |tz| clamp(wall, tz, min, max));
    // Why: digits half typed into a segment become its value once the reader
    // moves on (Tab, or a key in another segment).
    let leaving = |(at, _): &mut (DateSegment, String)| *at != segment || ev.key == Key::Tab;
    if let Some((at, digits)) = st.typed.take_if(leaving)
        && let Some(next) = digits.parse().ok().and_then(|v| set(st.wall, at, v))
    {
        st.wall = held(st, next);
    }
    match &ev.key {
        Key::Up | Key::Down => {
            let delta = if ev.key == Key::Up { 1 } else { -1 };
            st.typed = None;
            st.wall = held(st, step(st.wall, segment, delta));
        },
        Key::Backspace => st.typed = None,
        Key::Text(typed) if typed.chars().all(|c| c.is_ascii_digit()) => {
            let mut digits = match st.typed.take() {
                Some((at, digits)) if at == segment => digits,
                _ => String::new(),
            };
            digits.push_str(typed);
            if digits.len() < segment.digits() {
                st.typed = Some((segment, digits));
            } else if let Some(next) = digits.parse().ok().and_then(|v| set(st.wall, segment, v)) {
                st.wall = held(st, next);
            }
        },
        _ => return false,
    }
    true
}

const fn name(segment: DateSegment) -> &'static str {
    match segment {
        DateSegment::Year => "year",
        DateSegment::Month => "month",
        DateSegment::Day => "day",
        DateSegment::Hour => "hour",
        DateSegment::Minute => "minute",
    }
}

const fn word(segment: DateSegment) -> DateWords {
    match segment {
        DateSegment::Year => DateWords::Year,
        DateSegment::Month => DateWords::Month,
        DateSegment::Day => DateWords::Day,
        DateSegment::Hour => DateWords::Hour,
        DateSegment::Minute => DateWords::Minute,
    }
}

fn spoken_date(locale: Locale, wall: NaiveDateTime) -> String {
    let month = u8::try_from(wall.month()).ok().and_then(Month::from_number);
    match (month, u8::try_from(wall.day())) {
        (Some(m), Ok(day)) => date(locale, wall.year(), m, day),
        _ => super::format(wall),
    }
}

#[must_use]
pub(super) fn said(locale: Locale, wall: NaiveDateTime, zone_name: &str) -> String {
    let time = wall.format("%H:%M").to_string();
    DateWords::Said.say(
        locale,
        &[
            ("date", spoken_date(locale, wall).as_str()),
            ("time", time.as_str()),
            ("zone", zone_name),
        ],
    )
}

fn explain(locale: Locale, problem: DateProblem, wall: NaiveDateTime, zone_name: &str) -> String {
    let in_zone = |at: DateTime<Utc>| {
        zone(zone_name).map_or_else(
            || super::format(at.naive_utc()),
            |tz| {
                let local = at.with_timezone(&tz).naive_local();
                said(locale, local, zone_name)
            },
        )
    };
    match problem {
        DateProblem::UnknownZone => DateWords::UnknownZone.say(locale, &[("zone", zone_name)]),
        DateProblem::Skipped(at) => DateWords::Skipped.say(
            locale,
            &[
                ("time", wall.format("%H:%M").to_string().as_str()),
                ("zone", zone_name),
                ("shifted", at.format("%H:%M").to_string().as_str()),
            ],
        ),
        DateProblem::BeforeMin(min) => {
            DateWords::BeforeMin.say(locale, &[("min", in_zone(min).as_str())])
        },
        DateProblem::AfterMax(max) => {
            DateWords::AfterMax.say(locale, &[("max", in_zone(max).as_str())])
        },
    }
}

impl<S> std::fmt::Debug for DateTimeInput<'_, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DateTimeInput")
            .field("key", &self.key)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}
