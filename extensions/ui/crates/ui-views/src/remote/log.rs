//! The connection log under the paired phones: the same event of the same
//! phone, one after another, is one line saying how many times and between
//! when, in the app's language; the first lines show, then Show more. Also
//! the header's indicator, shown only while a paired phone is connected.

use chrono::{DateTime, Datelike, NaiveDateTime, Timelike};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{Empty, divided};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{RelayState, RemoteHost, RemoteIntent as I, RemotePageModel};
use crate::governance::touch_height;

pub const LOG_LENGTH: usize = 20;
pub const REMOTE_LOG_KEY: &str = "remote-log";

/// What happened to a phone, as the log names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LogEvent {
    Paired,
    #[default]
    Connected,
    Disconnected,
    Revoked,
    Refused,
}

/// One entry of the log as the host read it; times are wall-clock
/// milliseconds already in the person's own time zone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogEntry {
    pub phone: String,
    pub event: LogEvent,
    pub at: i64,
    pub since: i64,
    pub count: u32,
}

// One line the page shows: `count` events from `since` to `at`.
pub type LogLine = LogEntry;

// Why: the ledger already counts repeats; this merges the ones an older
// ledger stored one by one, keeping the first entry's time.
#[must_use]
pub fn connections(audit: &[LogEntry]) -> Vec<LogLine> {
    let mut lines: Vec<LogLine> = Vec::new();
    for entry in audit {
        let count = entry.count.max(1);
        match lines.last_mut() {
            Some(last) if last.phone == entry.phone && last.event == entry.event => {
                last.since = last.since.min(entry.since);
                last.count = last.count.saturating_add(count);
            },
            _ => lines.push(LogLine {
                phone: entry.phone.clone(),
                event: entry.event,
                at: entry.at,
                since: entry.since,
                count,
            }),
        }
    }
    lines
}

fn wall(ms: i64) -> NaiveDateTime {
    DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .naive_utc()
}

// Why: the short date and medium time each language's own convention
// writes, the app's language and not the system's.
fn time_of(at: NaiveDateTime, locale: Locale) -> String {
    let (h, m, s) = (at.hour(), at.minute(), at.second());
    match locale {
        Locale::En => {
            let half = if h < 12 { W::LogAm } else { W::LogPm };
            let h12 = if h % 12 == 0 { 12 } else { h % 12 };
            format!("{h12}:{m:02}:{s:02} {}", half.text(locale))
        },
        Locale::Es => format!("{h}:{m:02}:{s:02}"),
        Locale::Fr | Locale::Nl => format!("{h:02}:{m:02}:{s:02}"),
    }
}

fn date_of(at: NaiveDateTime, locale: Locale) -> String {
    let (y, mo, d) = (at.year(), at.month(), at.day());
    match locale {
        Locale::En => format!("{mo}/{d}/{y}"),
        Locale::Es => format!("{d}/{mo}/{y}"),
        Locale::Fr => format!("{d:02}/{mo:02}/{y}"),
        Locale::Nl => format!("{d}-{mo}-{y}"),
    }
}

#[must_use]
pub fn stamp(at: i64, locale: Locale) -> String {
    let at = wall(at);
    W::LogStamp.say(
        locale,
        &[
            ("date", date_of(at, locale).as_str()),
            ("time", time_of(at, locale).as_str()),
        ],
    )
}

// Why: both ends, or the second as a time alone when it is the same day.
#[must_use]
pub fn span(line: &LogLine, locale: Locale) -> (String, String) {
    let (from, to) = (wall(line.since), wall(line.at));
    let to = if from.date() == to.date() {
        time_of(to, locale)
    } else {
        stamp(line.at, locale)
    };
    (stamp(line.since, locale), to)
}

const fn event_words(event: LogEvent) -> W {
    match event {
        LogEvent::Paired => W::LogPaired,
        LogEvent::Connected => W::LogConnected,
        LogEvent::Disconnected => W::LogDisconnected,
        LogEvent::Revoked => W::LogRevoked,
        LogEvent::Refused => W::LogRefused,
    }
}

#[must_use]
pub fn line_text(line: &LogLine, locale: Locale) -> String {
    let said = event_words(line.event).say(locale, &[("name", line.phone.as_str())]);
    if line.count <= 1 {
        return W::LogOnce.say(
            locale,
            &[
                ("line", said.as_str()),
                ("at", stamp(line.at, locale).as_str()),
            ],
        );
    }
    let (from, to) = span(line, locale);
    W::LogTimes.say(
        locale,
        &[
            ("line", said.as_str()),
            ("count", line.count.to_string().as_str()),
            ("from", from.as_str()),
            ("to", to.as_str()),
        ],
    )
}

// Why: the lines the page shows, the first twenty until Show more.
#[must_use]
pub fn shown_lines(model: &RemotePageModel) -> (Vec<LogLine>, bool) {
    let mut lines = connections(&model.log);
    let more = !model.log_open && lines.len() > LOG_LENGTH;
    if more {
        lines.truncate(LOG_LENGTH);
    }
    (lines, more)
}

// Why: the indicator names the first connected phone and how many there
// are, and only while the switch is on and the relay is up.
#[must_use]
pub fn indicator(model: &RemotePageModel) -> Option<(usize, &str)> {
    if !model.enabled || model.relay != RelayState::Connected {
        return None;
    }
    let mut online = model.phones.iter().filter(|p| p.online);
    let first = online.next()?;
    Some((1 + online.count(), first.name.as_str()))
}

#[must_use]
pub fn indicator_text(model: &RemotePageModel) -> Option<String> {
    let l = model.locale;
    indicator(model).map(|(count, name)| match count {
        1 => W::IndicatorOne.say(l, &[("name", name)]),
        n => W::IndicatorMany.say(l, &[("count", n.to_string().as_str())]),
    })
}

pub(super) fn section<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let card = Card::new(REMOTE_LOG_KEY).title(W::LogTitle.text(l), None);
    let (lines, more) = shown_lines(model);
    if lines.is_empty() {
        return card
            .child(
                Empty::new(
                    "remote-log-empty",
                    W::LogEmptyTitle.text(l),
                    W::LogEmpty.text(l),
                )
                .build(t, size),
            )
            .build(t);
    }
    let rows = lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            typography::body(t, size, line_text(line, l))
                .key(format!("remote-log-line-{i}"))
                .wrap()
        })
        .collect();
    let send = host.send;
    let show_more = more.then(|| {
        ButtonProps::new("remote-log-more", W::LogMore.text(l))
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .view(t, move |s: &mut S| send(s, I::ShowMoreLog))
            .min_h(touch_height(t, size))
    });
    card.child(
        col()
            .key("remote-log-rows")
            .w_full()
            .children(divided(t, "remote-log", rows))
            .children(show_more),
    )
    .build(t)
}
