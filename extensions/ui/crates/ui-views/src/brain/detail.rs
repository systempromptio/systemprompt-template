//! The open fact: its statement, fields, actions, why it is recalled and its
//! timeline.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::detail_acts::{acts, why};
use super::facts::fact_key;
use super::model::{FactBody, FactOpen};
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, strings};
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

fn ready<S: 'static>(
    t: &Tokens,
    open: &FactOpen,
    body: &FactBody,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let s = &t.layout.space;
    let about = col()
        .key("fact-about")
        .w_full()
        .gap(s.xxs)
        .child(typography::body(t, size, body.statement.clone()).wrap())
        .child(pair(
            t,
            "fact-source".to_owned(),
            (W::Source.text(locale), &body.source),
            size,
        ))
        .child(pair(
            t,
            "fact-recorded".to_owned(),
            (W::Recorded.text(locale), &body.when.absolute),
            size,
        ));
    let mut fields = col().key("fact-fields").w_full().gap(s.xxs).child(heading(
        t,
        W::Fields.text(locale),
        size,
    ));
    for (i, (name, value)) in body.fields.iter().enumerate() {
        fields = fields.child(pair(t, format!("field-{i}"), (name, value), size));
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
        timeline = timeline.child(dated(
            t,
            format!("revision-{}", line.id.as_str()),
            strings::timeline_label(locale, &line.change, &line.by, &line.when.absolute),
            (&line.change, &line.by, ago_words(locale, line.when.ago_ms)),
            size,
        ));
    }
    let mut all = col().w_full().gap(s.lg).child(about);
    if !body.fields.is_empty() {
        all = all.child(fields);
    }
    all = all
        .children(acts(t, &open.acts, (size, locale), host))
        .children(why(t, &open.why, (size, locale)));
    all.child(
        col()
            .w_full()
            .gap(s.xxs)
            .child(heading(t, W::Timeline.text(locale), size))
            .child(timeline),
    )
}
