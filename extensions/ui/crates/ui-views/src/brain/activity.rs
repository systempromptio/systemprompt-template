//! The Activity tab: what the Brain gave each agent session and what it held
//! back.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::model::{BrainPage, Recall, RecallAudience, RecallDay};
use super::page::{act, intro, read_state};
use super::recall::opened;
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;

pub(super) const RECALLS_KEY: &str = "brain-recalls";
const LOADING_ROWS: usize = 4;

fn audience<S: 'static>(t: &Tokens, page: &BrainPage, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let options = RecallAudience::ALL
        .iter()
        .map(|a| strings::audience(locale, *a).to_owned())
        .collect();
    let picked = RecallAudience::ALL.iter().position(|a| *a == page.audience);
    let switch = SegmentedProps::new("brain-audience", W::Audience.text(locale), options)
        .selected(picked)
        .view(t, move |state: &mut S, index: usize| {
            if let Some(audience) = RecallAudience::ALL.get(index) {
                send(state, BrainIntent::Audience(*audience));
            }
        });
    row().key("brain-audience-row").child(switch)
}

fn title(recall: &Recall, locale: Locale) -> String {
    let time = recall
        .when
        .absolute
        .rsplit_once(", ")
        .map_or(recall.when.absolute.as_str(), |(_, time)| time);
    let line = strings::recall_line(locale, &recall.client, time);
    recall.project.as_ref().map_or_else(
        || line.clone(),
        |project| format!("{line} \u{b7} {project}"),
    )
}

fn day<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    day: &RecallDay,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = page.locale;
    let label = match day.days_ago {
        0 => M::Today.text(locale).to_owned(),
        1 => M::Yesterday.text(locale).to_owned(),
        _ => day.date.clone(),
    };
    let mut root = col()
        .key(format!("recall-day-{}", day.day))
        .role("list")
        .label(label.clone())
        .w_full()
        .child(
            SectionHeader::new("day-head", label)
                .count(day.recalls.len())
                .build(t),
        );
    for recall in &day.recalls {
        let id = recall.id.clone();
        let open = page.open_recall.as_ref().filter(|(at, _)| *at == recall.id);
        let line = ListRow::new(
            format!("recall-{}", recall.id.as_str()),
            title(recall, locale),
        )
        .subtitle(strings::recall_counts(
            locale,
            usize::try_from(recall.given).unwrap_or(usize::MAX),
            usize::try_from(recall.held).unwrap_or(usize::MAX),
        ))
        .meta(ago_words(locale, recall.when.ago_ms))
        .selected(open.is_some())
        .tall()
        .size_class(size)
        .on_press(move |state: &mut S| send(state, BrainIntent::OpenRecall(id.clone())))
        .build(t)
        .description(recall.when.absolute.clone());
        root = root.child(match open {
            Some((at, load)) => col()
                .key(format!("recall-frame-{}", recall.id.as_str()))
                .w_full()
                .radius(t.layout.surface_radius)
                .border(t.layout.edge, t.kit.c.border_base)
                .clip_rounded(t.layout.surface_radius)
                .child(line)
                .child(opened(
                    t,
                    page,
                    (at, &recall.session, load),
                    (size, locale),
                    send,
                )),
            None => line,
        });
    }
    root
}

pub(super) fn activity<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out = vec![intro(
        t,
        "activity-intro",
        M::ActivityIntro.text(locale),
        size,
    )];
    if page.admin {
        out.push(audience(t, page, send));
    }
    if let Some(state) = read_state(
        t,
        RECALLS_KEY,
        &page.recalls,
        (size, locale),
        (LOADING_ROWS, send),
    ) {
        out.push(state);
        return out;
    }
    let Load::Ready(days) = &page.recalls else {
        return out;
    };
    if days.is_empty() {
        out.push(
            Empty::new(
                "brain-recalls-empty",
                W::TabActivity.text(locale),
                W::RecallsEmpty.text(locale),
            )
            .build(t, size),
        );
        return out;
    }
    out.push(
        col()
            .key(RECALLS_KEY)
            .w_full()
            .gap(t.layout.space.md)
            .children(days.iter().map(|d| day(t, page, d, size, send))),
    );
    if page.recalls_more {
        out.push(act(
            t,
            ("recalls-more", M::MoreRecalls.text(locale)),
            ButtonKind::Secondary,
            size,
            (send, BrainIntent::MoreRecalls),
        ));
    }
    out
}
