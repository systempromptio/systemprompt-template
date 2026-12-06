// The connection log under the paired phones: a repeated event is one line
// with its count and span, the first twenty show and then Show more, the
// times follow the app's language, and the header's indicator shows only
// while a paired phone is connected.

use chrono::NaiveDate;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::remote::{
    LOG_LENGTH, LogEntry, LogEvent, PairedPhone, REMOTE_INDICATOR_KEY, REMOTE_LOG_KEY, RelayState,
    RemoteHost, RemoteIntent, RemoteLoad, RemotePageModel, connections, indicator, line_text,
    remote_live, remote_page, shown_lines, span, stamp,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{BRAND, REGULAR, has, run, tokens};

struct App {
    page: RemotePageModel,
    name: TextEdit,
    sent: Vec<RemoteIntent>,
}

fn send(app: &mut App, intent: RemoteIntent) {
    app.sent.push(intent);
}

const fn name(app: &mut App) -> &mut TextEdit {
    &mut app.name
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let host = RemoteHost {
        send,
        name: &app.name,
        edit: name,
    };
    let page = remote_page(t, &app.page, host, SizeClass::Regular, &mut layer);
    root(page, layer)
}

fn header(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let live = remote_live(t, &app.page, send, SizeClass::Regular);
    root(live.unwrap_or_else(col), Vec::new())
}

fn at(day: u32, h: u32, m: u32, s: u32) -> i64 {
    NaiveDate::from_ymd_opt(2026, 11, day)
        .and_then(|d| d.and_hms_opt(h, m, s))
        .map_or(0, |t| t.and_utc().timestamp_millis())
}

fn entry(phone: &str, event: LogEvent, (since, at): (i64, i64), count: u32) -> LogEntry {
    LogEntry {
        phone: phone.to_owned(),
        event,
        at,
        since,
        count,
    }
}

fn phone(name: &str, online: bool) -> PairedPhone {
    PairedPhone {
        id: RowRef(name.to_owned()),
        name: name.to_owned(),
        online,
        ..PairedPhone::default()
    }
}

fn model(log: Vec<LogEntry>) -> RemotePageModel {
    RemotePageModel {
        load: RemoteLoad::Ready,
        enabled: true,
        relay: RelayState::Connected,
        phones: vec![phone("Pixel", false)],
        log,
        ..RemotePageModel::default()
    }
}

fn app(page: RemotePageModel) -> App {
    App {
        page,
        name: TextEdit::default(),
        sent: Vec::new(),
    }
}

fn alternating(n: usize) -> Vec<LogEntry> {
    (0..n)
        .map(|i| {
            let event = if i % 2 == 0 {
                LogEvent::Connected
            } else {
                LogEvent::Disconnected
            };
            let when = at(24, 8, 0, 0) + i64::try_from(i).unwrap_or(0) * 1000;
            entry("Pixel", event, (when, when), 1)
        })
        .collect()
}

#[test]
fn a_repeated_event_is_one_line_with_count_and_span() {
    let log = vec![
        entry(
            "Pixel",
            LogEvent::Connected,
            (at(24, 9, 0, 0), at(24, 9, 10, 44)),
            3,
        ),
        entry(
            "Pixel",
            LogEvent::Connected,
            (at(24, 8, 28, 3), at(24, 8, 28, 3)),
            1,
        ),
        entry(
            "iPhone",
            LogEvent::Connected,
            (at(23, 7, 0, 0), at(23, 7, 0, 0)),
            1,
        ),
    ];
    let lines = connections(&log);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].count, 4);
    assert_eq!(lines[0].since, at(24, 8, 28, 3));
    assert_eq!(
        lines[0].at,
        at(24, 9, 10, 44),
        "the first entry's time is kept"
    );
    assert_eq!(
        line_text(&lines[0], Locale::Es),
        "Pixel se conectó 4 veces, 24/11/2026, 8:28:03 – 9:10:44"
    );
    assert_eq!(
        line_text(&lines[1], Locale::En),
        "iPhone connected, 11/23/2026, 7:00:00 AM"
    );
}

#[test]
fn a_143_flood_is_one_line() {
    let log: Vec<LogEntry> = (0..143)
        .map(|i| {
            let when = at(24, 8, 28, 3) + i64::from(i) * 1000;
            entry("Pixel", LogEvent::Connected, (when, when), 0)
        })
        .rev()
        .collect();
    let lines = connections(&log);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].count, 143, "an entry with no count counts once");
    let rt = run(app(model(log)), view, REGULAR, false);
    assert!(has(&rt, "remote-log-line-0"));
    assert!(!has(&rt, "remote-log-line-1"));
    assert!(!has(&rt, "remote-log-more"));
}

#[test]
fn first_view_is_twenty_then_show_more() {
    let mut page = model(alternating(30));
    let (lines, more) = shown_lines(&page);
    assert_eq!((lines.len(), more), (LOG_LENGTH, true));
    let mut rt = run(app(page.clone()), view, (1280.0, 4000.0), false);
    assert!(has(&rt, REMOTE_LOG_KEY));
    assert!(has(&rt, "remote-log-line-19"));
    assert!(!has(&rt, "remote-log-line-20"));
    Run::tap(&mut rt, "remote-log-more");
    rt.frame(0.0);
    let sent = crate::views_support::read(&mut rt, |a| a.sent.clone());
    assert_eq!(sent, vec![RemoteIntent::ShowMoreLog]);
    page.log_open = true;
    let (lines, more) = shown_lines(&page);
    assert_eq!((lines.len(), more), (30, false));
    let rt = run(app(page), view, REGULAR, false);
    assert!(has(&rt, "remote-log-line-29"));
    assert!(!has(&rt, "remote-log-more"));
}

#[test]
fn an_empty_log_says_no_connections_yet() {
    let rt = run(app(model(Vec::new())), view, REGULAR, false);
    assert!(has(&rt, "remote-log-empty"));
}

#[test]
fn same_day_span_shows_time_only() {
    let same = connections(&[entry(
        "Pixel",
        LogEvent::Disconnected,
        (at(24, 8, 28, 3), at(24, 9, 10, 44)),
        2,
    )]);
    assert_eq!(
        span(&same[0], Locale::En),
        ("11/24/2026, 8:28:03 AM".to_owned(), "9:10:44 AM".to_owned())
    );
    let apart = connections(&[entry(
        "Pixel",
        LogEvent::Disconnected,
        (at(24, 8, 28, 3), at(25, 9, 10, 44)),
        2,
    )]);
    assert_eq!(span(&apart[0], Locale::Es).1, "25/11/2026, 9:10:44");
}

#[test]
fn stamp_follows_app_locale() {
    let when = at(24, 20, 28, 3);
    assert_eq!(stamp(when, Locale::En), "11/24/2026, 8:28:03 PM");
    assert_eq!(stamp(when, Locale::Es), "24/11/2026, 20:28:03");
    assert_eq!(stamp(when, Locale::Fr), "24/11/2026 20:28:03");
    assert_eq!(stamp(when, Locale::Nl), "24-11-2026, 20:28:03");
}

#[test]
fn indicator_only_while_connected() {
    let mut page = model(Vec::new());
    assert_eq!(indicator(&page), None, "no phone online");
    page.phones = vec![phone("Pixel", true), phone("iPhone", true)];
    assert_eq!(indicator(&page), Some((2, "Pixel")));
    let rt = run(app(page.clone()), header, REGULAR, false);
    assert!(has(&rt, REMOTE_INDICATOR_KEY));
    page.relay = RelayState::Connecting;
    assert_eq!(indicator(&page), None);
    let rt = run(app(page.clone()), header, REGULAR, false);
    assert!(!has(&rt, REMOTE_INDICATOR_KEY));
    page.relay = RelayState::Connected;
    page.enabled = false;
    assert_eq!(indicator(&page), None);
}
