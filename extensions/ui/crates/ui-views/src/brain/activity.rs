//! The Activity tab: what the Brain gave each agent session and what it held
//! back.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::model::{BrainPage, Recall, RecallAudience, RecallDay};
use super::page::{act, intro, read_state};
use super::recall::opened;
use super::strings::{BrainWords as W, MoreWords as M, count};
use super::{BrainIntent, Dispatch, strings};

pub(super) const RECALLS_KEY: &str = "brain-recalls";
const LOADING_ROWS: usize = 4;
const NO_SESSION: &str = "-";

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

fn clock(recall: &Recall) -> &str {
    recall
        .when
        .absolute
        .rsplit_once(", ")
        .map_or(recall.when.absolute.as_str(), |(_, time)| time)
}

fn title(recall: &Recall) -> String {
    recall.project.as_ref().map_or_else(
        || recall.client.clone(),
        |project| format!("{} \u{b7} {project}", recall.client),
    )
}

fn counts(locale: Locale, (given, held): (u32, u32)) -> String {
    strings::recall_counts(
        locale,
        usize::try_from(given).unwrap_or(usize::MAX),
        usize::try_from(held).unwrap_or(usize::MAX),
    )
}

#[must_use]
pub(super) fn sessions(recalls: &[Recall]) -> Vec<&[Recall]> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=recalls.len() {
        let breaks = recalls.get(i).is_none_or(|next| {
            recalls
                .get(i - 1)
                .is_none_or(|prev| prev.session != next.session || next.session == NO_SESSION)
        });
        if breaks {
            if let Some(run) = recalls.get(start..i) {
                out.push(run);
            }
            start = i;
        }
    }
    out
}

fn group<S: 'static>(
    t: &Tokens,
    run: &[Recall],
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Option<El> {
    let first = run.first()?;
    let id = first.id.clone();
    let given = run.iter().map(|r| r.given).sum();
    let held = run.iter().map(|r| r.held).sum();
    let n = run.len();
    let many = Plural::new(M::RecallGroupOne, M::RecallGroupOther)
        .key(locale, u64::try_from(n).unwrap_or(u64::MAX))
        .say(locale, &[("count", &count(locale, n))]);
    Some(
        ListRow::new(format!("recall-group-{}", first.id.as_str()), title(first))
            .subtitle(format!("{many} \u{b7} {}", counts(locale, (given, held))))
            .meta(clock(first).to_owned())
            .tall()
            .size_class(size)
            .on_press(move |state: &mut S| send(state, BrainIntent::OpenRecall(id.clone())))
            .build(t)
            .description(first.when.absolute.clone()),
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
    let holds_open = |run: &[Recall]| {
        page.open_recall
            .as_ref()
            .is_some_and(|(at, _)| run.iter().any(|r| r.id == *at))
    };
    for run in sessions(&day.recalls) {
        if run.len() > 1 && !holds_open(run) {
            root = root.children(group(t, run, (size, locale), send));
            continue;
        }
        root = root.children(
            run.iter()
                .map(|recall| one(t, page, recall, (size, locale), send)),
        );
    }
    root
}

fn one<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    recall: &Recall,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let id = recall.id.clone();
    let open = page.open_recall.as_ref().filter(|(at, _)| *at == recall.id);
    let line = ListRow::new(format!("recall-{}", recall.id.as_str()), title(recall))
        .subtitle(counts(locale, (recall.given, recall.held)))
        .meta(clock(recall).to_owned())
        .selected(open.is_some())
        .tall()
        .size_class(size)
        .on_press(move |state: &mut S| send(state, BrainIntent::OpenRecall(id.clone())))
        .build(t)
        .description(recall.when.absolute.clone());
    match open {
        Some((at, load)) => surface::shape(
            t,
            col()
                .key(format!("recall-frame-{}", recall.id.as_str()))
                .w_full(),
            Elevation::Flat,
            Notch::Medium,
        )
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
    }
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

#[cfg(test)]
mod tests {
    use super::sessions;
    use crate::brain::model::Recall;
    use crate::drive::When;
    use crate::transcript::RowRef;

    fn recall(id: &str, session: &str) -> Recall {
        Recall {
            id: RowRef(id.to_owned()),
            when: When {
                ago_ms: 0,
                absolute: "1 Jan 2026, 09:00".to_owned(),
            },
            client: "claude-code".to_owned(),
            session: session.to_owned(),
            project: None,
            given: 1,
            held: 0,
        }
    }

    #[test]
    fn consecutive_recalls_of_one_session_fold_together() {
        let all = [
            recall("a", "s1"),
            recall("b", "s1"),
            recall("c", "s2"),
            recall("d", "-"),
            recall("e", "-"),
            recall("f", "s1"),
        ];
        let runs: Vec<Vec<&str>> = sessions(&all)
            .iter()
            .map(|run| run.iter().map(|r| r.id.0.as_str()).collect())
            .collect();
        assert_eq!(
            runs,
            vec![vec!["a", "b"], vec!["c"], vec!["d"], vec!["e"], vec!["f"]]
        );
    }
}
