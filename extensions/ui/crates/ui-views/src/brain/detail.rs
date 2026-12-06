//! The open fact: its statement, fields, actions, why it is recalled and its
//! timeline.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::detail_acts::acts;
use super::detail_fields::{SUMMARY_FIELDS, humane};
use super::detail_why::why;
use super::facts::fact_key;
use super::model::{FactBody, FactOpen, FactState, Recorder};
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::{StateWords, button, failed};
use crate::drive::{ago_words, dated, pair, touch_target};

pub(crate) const FACT_DETAIL_KEY: &str = "brain-fact";
pub const FACT_HEADING_KEY: &str = "brain-fact-heading";

const BODY_LINES: usize = 3;

fn fact_body<S: 'static>(t: &Tokens, open: &FactOpen, size: SizeClass, host: BrainHost<S>) -> El {
    let locale = open.locale;
    let send = host.send;
    match &open.body {
        Load::Idle | Load::Loading => col()
            .key("fact-loading")
            .role("status")
            .label(W::FactLoading.text(locale))
            .busy(true)
            .w_full()
            .child(
                Skeleton::new("fact-lines", W::FactLoading.text(locale))
                    .lines(BODY_LINES)
                    .build(t)
                    .a11y_hidden(),
            ),
        Load::Failed(BrainFailure::NotFound | BrainFailure::Tombstoned) => {
            gone(t, (size, locale), send)
        },
        Load::Failed(failure) => {
            let props =
                ButtonProps::new("fact-retry", W::Retry.text(locale)).kind(ButtonKind::Secondary);
            let retry = button(t, &props, size, move |st: &mut S| {
                send(st, BrainIntent::RetryLoad);
            });
            let words = StateWords {
                key: "fact-failed",
                title: W::Fact.text(locale),
                cause: strings::failure(locale, *failure),
                next: strings::next(locale, *failure),
            };
            failed(t, &words, size, retry)
        },
        Load::Ready(body) => ready(t, open, body, (size, locale), host),
    }
}

pub fn fact_detail<S: 'static>(
    t: &Tokens,
    open: &FactOpen,
    size: SizeClass,
    host: BrainHost<S>,
) -> El {
    let locale = open.locale;
    let send = host.send;
    let s = &t.layout.space;
    let heading = typography::section_title(t, size, open.title.clone())
        .key(FACT_HEADING_KEY)
        .level(1)
        .wrap()
        .focusable(true)
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        );
    let mut bar = row()
        .key("fact-header")
        .w_full()
        .min_h(t.layout.row_tall.max(touch_target(t, size)))
        .px(s.md)
        .py(s.xs)
        .gap(s.xs)
        .center_y()
        .child(col().grow(1.0).shrink().min_w(s.none).child(heading));
    if !size.is_compact() {
        bar = bar.child(
            IconButtonProps::new("fact-close", &glyphs::CLOSE, W::CloseFact.text(locale))
                .kind(IconButtonKind::Ghost)
                .view(t, move |state: &mut S| send(state, BrainIntent::CloseFact)),
        );
    }
    let body = fact_body(t, open, size, host);
    col()
        .key(FACT_DETAIL_KEY)
        .role("document")
        .label(open.title.clone())
        .w_full()
        .h_full()
        .min_h(s.none)
        .focus_return(fact_key(open.id.as_str()))
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if ev.key != Key::Escape {
                return false;
            }
            send(state, BrainIntent::CloseFact);
            true
        })
        .child(bar)
        .child(
            col()
                .key("fact-scroll")
                .w_full()
                .grow(1.0)
                .min_h(s.none)
                .scroll(ScrollSpec::default())
                .px(s.md)
                .pb(s.md)
                .gap(s.lg)
                .child(body),
        )
}

fn heading(t: &Tokens, words: &str, size: SizeClass) -> El {
    typography::item_title(t, size, words)
        .role("heading")
        .level(2)
}

fn gone<S: 'static>(t: &Tokens, (size, locale): (SizeClass, Locale), send: Dispatch<S>) -> El {
    let props =
        ButtonProps::new("fact-gone-close", M::Close.text(locale)).kind(ButtonKind::Secondary);
    let close = button(t, &props, size, move |st: &mut S| {
        send(st, BrainIntent::CloseFact);
    });
    Callout::new(
        "fact-gone",
        CalloutTone::Info,
        M::GoneTitle.text(locale),
        M::GoneCause.text(locale),
    )
    .size_class(size)
    .build(t)
    .child(row().key("fact-gone-action").child(close))
}

fn source_line(body: &FactBody, locale: Locale) -> String {
    match &body.entered {
        Some(Recorder::Named(name)) => M::EnteredBy.say(locale, &[("name", name)]),
        Some(Recorder::Teammate) => M::EnteredByTeam.text(locale).to_owned(),
        None => body.source.clone(),
    }
}

fn actor(by: &str, locale: Locale) -> String {
    match by {
        "" => M::ByTeammate.text(locale).to_owned(),
        "system" => M::ByBrain.text(locale).to_owned(),
        named => named.to_owned(),
    }
}

fn field<'a>(body: &'a FactBody, name: &str) -> Option<&'a str> {
    body.fields
        .iter()
        .find(|(label, _)| label == name)
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.is_empty())
}

fn summary(t: &Tokens, body: &FactBody, (size, locale): (SizeClass, Locale)) -> El {
    let s = &t.layout.space;
    let mut marks = row().key("fact-marks").gap(s.xs).flex_wrap().center_y();
    if let Some(kind) = field(body, SUMMARY_FIELDS[0]) {
        marks = marks.child(
            Chip::new("fact-kind", kind)
                .size(ChipSize::Sm)
                .size_class(size)
                .build(t),
        );
    }
    let state = field(body, SUMMARY_FIELDS[2])
        .and_then(|status| FactState::from_key(&status.to_lowercase()));
    if let Some(state) = state {
        marks = marks.child(
            Chip::new("fact-status", strings::status(locale, state))
                .size(ChipSize::Sm)
                .selected(true)
                .size_class(size)
                .build(t),
        );
    }
    let mut about = col()
        .key("fact-summary")
        .w_full()
        .gap(s.xs)
        .child(heading(t, M::Summary.text(locale), size))
        .child(typography::body(t, size, body.statement.clone()).wrap())
        .child(marks);
    if let Some(subject) = field(body, SUMMARY_FIELDS[1]) {
        about = about.child(pair(
            t,
            "fact-subject".to_owned(),
            (M::SubjectWord.text(locale), subject),
            size,
        ));
    }
    about
        .child(pair(
            t,
            "fact-source".to_owned(),
            (W::Source.text(locale), &source_line(body, locale)),
            size,
        ))
        .child(pair(
            t,
            "fact-recorded".to_owned(),
            (W::Recorded.text(locale), &body.when.absolute),
            size,
        ))
}

fn ready<S: 'static>(
    t: &Tokens,
    open: &FactOpen,
    body: &FactBody,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let s = &t.layout.space;
    let mut fields = col().key("fact-fields").w_full().gap(s.xxs).child(heading(
        t,
        W::Fields.text(locale),
        size,
    ));
    let mut shown = 0;
    for (i, (name, value)) in body.fields.iter().enumerate() {
        if SUMMARY_FIELDS.contains(&name.as_str()) {
            continue;
        }
        let (name, value) = humane(locale, name, value);
        fields = fields.child(pair(t, format!("field-{i}"), (&name, &value), size));
        shown += 1;
    }
    let mut timeline = col()
        .key("fact-timeline")
        .role("list")
        .label(W::Timeline.text(locale))
        .w_full()
        .gap(s.xxs);
    if body.timeline.is_empty() {
        timeline = timeline.child(typography::meta(t, size, W::NoTimeline.text(locale)));
    }
    for line in &body.timeline {
        let by = actor(&line.by, locale);
        timeline = timeline.child(dated(
            t,
            format!("revision-{}", line.id.as_str()),
            strings::timeline_label(locale, &line.change, &by, &line.when.absolute),
            (&line.change, &by, ago_words(locale, line.when.ago_ms)),
            size,
        ));
    }
    let mut all = col()
        .w_full()
        .gap(s.lg)
        .child(summary(t, body, (size, locale)));
    if shown > 0 {
        all = all.child(fields);
    }
    all = all
        .children(acts(t, &open.acts, (size, locale), host))
        .children(why(t, &open.why, (size, locale)));
    all.child(
        col()
            .key("fact-history")
            .w_full()
            .gap(s.xxs)
            .child(heading(t, M::History.text(locale), size))
            .child(timeline),
    )
}
