//! The detail's recent runs, each its state chip, when and how long, which
//! opens the run; and the history of the task's changes, who and when.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{glyphs, typography};

use crate::governance::{touch_height, two_line_height};
use crate::scheduled::list::run_tone;
use crate::scheduled::model::{ChangeEntry, RoutineChange, RunSummary, ScheduledDetail};
use crate::scheduled::strings::{ScheduledWords as W, count, one, run_key, since, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

type Cx = (SizeClass, Locale);

fn run_row<S: 'static>(t: &Tokens, run: &RunSummary, (size, l): Cx, send: Dispatch<S>) -> El {
    let key = format!("scheduled-run-{}", run.id.as_str());
    let state = word(l, run_key(run.state));
    let when = since(l, run.ago);
    let long = run
        .minutes
        .map(|m| count(l, W::Duration, usize::try_from(m).unwrap_or(usize::MAX)));
    let spoken = long.as_ref().map_or_else(
        || format!("{state}, {when}"),
        |d| format!("{state}, {when}, {d}"),
    );
    let id = run.id.clone();
    row()
        .key(key.clone())
        .role("listitem")
        .label(spoken)
        .focusable(true)
        .w_full()
        .min_h(touch_height(t, size))
        .gap(t.layout.space.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(t.kit.c.hover)
        .on_press(move |s: &mut S| send(s, ScheduledIntent::OpenRun(id.clone())))
        .child(
            Chip::new(format!("{key}-state"), state)
                .tone(run_tone(run.state))
                .size_class(size)
                .build(t)
                .a11y_hidden(),
        )
        .child(
            typography::meta(t, size, when)
                .grow(1.0)
                .shrink()
                .truncate()
                .a11y_hidden(),
        )
        .children(long.map(|d| typography::meta(t, size, d).a11y_hidden()))
}

pub(crate) fn runs<S: 'static>(
    t: &Tokens,
    model: &ScheduledDetail,
    cx: Cx,
    send: Dispatch<S>,
) -> El {
    let (size, l) = cx;
    let id = model.routine.id.clone();
    let mut list = col()
        .key("scheduled-runs")
        .role("list")
        .label(word(l, W::RecentRuns))
        .w_full()
        .gap(t.layout.space.xxs);
    list = if model.runs.is_empty() {
        list.child(
            Empty::new(
                "scheduled-runs-empty",
                word(l, W::NoRuns),
                word(l, W::RunsEmptyLine),
            )
            .glyph(&glyphs::REFRESH)
            .build(t, size),
        )
    } else {
        list.children(model.runs.iter().map(|r| run_row(t, r, cx, send)))
    };
    col()
        .key("scheduled-runs-section")
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::section_title(t, size, word(l, W::RecentRuns)).role("heading"))
        .child(list)
        .child(
            row().key("scheduled-all-runs-row").w_full().child(
                ButtonProps::new("scheduled-all-runs", word(l, W::AllRuns))
                    .kind(ButtonKind::Secondary)
                    .view(t, move |s: &mut S| {
                        send(s, ScheduledIntent::AllRuns(id.clone()));
                    })
                    .min_h(touch_height(t, size)),
            ),
        )
}

const fn change_key(change: RoutineChange) -> W {
    match change {
        RoutineChange::Created => W::ChangeCreated,
        RoutineChange::Edited => W::ChangeEdited,
        RoutineChange::ScheduleChanged => W::ChangeSchedule,
        RoutineChange::PromptChanged => W::ChangePrompt,
        RoutineChange::Paused => W::ChangePaused,
        RoutineChange::Resumed => W::ChangeResumed,
    }
}

fn change_row(t: &Tokens, entry: &ChangeEntry, (size, l): Cx) -> El {
    let what = one(l, change_key(entry.change), ("who", &entry.who));
    let when = since(l, entry.ago);
    col()
        .key(format!("scheduled-change-{}", entry.id.as_str()))
        .role("listitem")
        .label(format!("{what}, {when}"))
        .w_full()
        .min_h(two_line_height(t, size))
        .gap(t.layout.space.xxs)
        .child(typography::body(t, size, what).a11y_hidden())
        .child(typography::meta(t, size, when).a11y_hidden())
}

pub(crate) fn history(t: &Tokens, model: &ScheduledDetail, cx: Cx) -> El {
    let (size, l) = cx;
    let list = col()
        .key("scheduled-history")
        .role("list")
        .label(word(l, W::History))
        .w_full()
        .gap(t.layout.space.xxs);
    let list = if model.history.is_empty() {
        list.child(
            Empty::new(
                "scheduled-history-empty",
                word(l, W::NoHistory),
                word(l, W::HistoryEmptyLine),
            )
            .glyph(&kit_glyphs::FILE_TEXT)
            .build(t, size),
        )
    } else {
        list.children(model.history.iter().map(|e| change_row(t, e, cx)))
    };
    col()
        .key("scheduled-history-section")
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::section_title(t, size, word(l, W::History)).role("heading"))
        .child(list)
}
