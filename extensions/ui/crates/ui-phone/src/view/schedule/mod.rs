//! One schedule on its own pushed page, in one column: what it is (status,
//! agent, cadence, next and last run), run now and pause or resume, its
//! runs, the questions its runs ask, the changes an agent proposes to it,
//! and editing or deleting it. What the phone's client has no call for is
//! drawn as not offered, with its reason, never as a dead control.

mod words;

use systemprompt_identifiers::ScheduledJobId;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography::{TextRole, role};

use super::states::{Empty, empty_line, grouped_page};
use super::{Ctx, control, schedules, touch};
use crate::clock::{absolute, relative};
use crate::model::{ScheduleNote, ScheduleRow};
use crate::route::Destination;
use crate::state::PhoneState;
use words::ScheduleWords as W;

fn status(c: &Ctx<'_>, key: &str, words: String) -> El {
    role(c.t, c.size, TextRole::Body, words.clone())
        .key(key.to_owned())
        .role("status")
        .label(words)
        .color(c.t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(c.t.layout.space.md)
}

fn fact(c: &Ctx<'_>, key: &str, title: &str, value: String, meta: Option<String>) -> El {
    let label = meta.as_ref().map_or_else(
        || format!("{title}: {value}"),
        |meta| format!("{title}: {value}, {meta}"),
    );
    let mut entry = GroupedRow::new(key.to_owned(), title.to_owned())
        .subtitle(value)
        .label(label);
    if let Some(meta) = meta {
        entry = entry.meta(meta);
    }
    entry.build(c.t)
}

fn facts(c: &Ctx<'_>, l: Locale, schedule: &ScheduleRow) -> El {
    let state = schedule
        .paused
        .clone()
        .unwrap_or_else(|| W::Active.text(l).to_owned());
    let (next, soon) = match (&schedule.paused, schedule.next_at) {
        (None, Some(at)) => (absolute(at), Some(relative(c.now, at))),
        _ => (W::NoNextRun.text(l).to_owned(), None),
    };
    let last = schedule
        .last_at
        .map_or_else(|| W::NeverRan.text(l).to_owned(), absolute);
    GroupedCard::new("schedule-facts", grouped::inset(c.t, None))
        .rows([
            fact(c, "schedule-status", W::Status.text(l), state, None),
            fact(
                c,
                "schedule-agent",
                W::Agent.text(l),
                schedule.agent.clone(),
                None,
            ),
            fact(
                c,
                "schedule-cadence",
                W::Cadence.text(l),
                schedule.every.clone(),
                Some(schedule.cadence.clone()),
            ),
            fact(c, "schedule-next", W::NextRun.text(l), next, soon),
            fact(c, "schedule-last", W::LastRun.text(l), last, None),
        ])
        .build(c.t)
}

fn actions(c: &Ctx<'_>, l: Locale, schedule: &ScheduleRow) -> El {
    let (id, busy) = (schedule.id.clone(), schedule.changing);
    let toggled = id.clone();
    let toggle = if schedule.paused.is_some() {
        schedules::button(
            c,
            "schedule-detail-resume".to_owned(),
            W::Resume.text(l),
            busy,
            move |s: &mut PhoneState| s.resume_schedule(toggled.clone()),
        )
    } else {
        schedules::button(
            c,
            "schedule-detail-pause".to_owned(),
            W::Pause.text(l),
            busy,
            move |s: &mut PhoneState| s.pause_schedule(toggled.clone()),
        )
    };
    let fire = schedules::button(
        c,
        "schedule-detail-run".to_owned(),
        W::RunNow.text(l),
        busy,
        move |s: &mut PhoneState| s.run_schedule_now(id.clone()),
    );
    row()
        .key("schedule-detail-actions")
        .w_full()
        .busy(busy)
        .gap(c.t.layout.space.sm)
        .child(fire)
        .child(toggle)
}

// Why: an action the phone's client has no call for: shown, held off, and
// its reason said under it, so the person knows where it is done instead.
fn not_offered(c: &Ctx<'_>, key: &str, action: &str, why: &str) -> El {
    let press = ButtonProps::new(format!("{key}-press"), action)
        .size(control(c.size))
        .kind(ButtonKind::Secondary)
        .disabled(true)
        .view(c.t, |_: &mut PhoneState| {});
    col()
        .key(key.to_owned())
        .w_full()
        .gap(c.t.layout.space.xs)
        .child(touch(press, c))
        .child(status(c, &format!("{key}-why"), why.to_owned()))
}

fn section(c: &Ctx<'_>, key: &str, heading: &str, body: Vec<El>) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .gap(c.t.layout.space.sm)
        .child(grouped::section_label(
            c.t,
            format!("{key}-heading"),
            heading,
        ))
        .children(body)
}

fn runs(c: &Ctx<'_>, s: &PhoneState, schedule: &ScheduleRow) -> El {
    let l = s.locale;
    let mut body = Vec::new();
    if let Some(fired @ ScheduleNote::Fired { name, .. }) = &s.schedules.note
        && *name == schedule.name
    {
        body.push(schedules::note(c, fired));
    }
    body.push(touch(
        ButtonProps::new("schedule-all-runs", W::AllRuns.text(l))
            .size(control(c.size))
            .kind(ButtonKind::Ghost)
            .view(c.t, |s: &mut PhoneState| s.go(Destination::Runs)),
        c,
    ));
    body.push(not_offered(
        c,
        "schedule-runs",
        W::ScheduleRuns.text(l),
        W::RunsNotOffered.text(l),
    ));
    section(c, "schedule-runs-section", W::Runs.text(l), body)
}

fn offered_later(c: &Ctx<'_>, l: Locale) -> Vec<El> {
    vec![
        section(
            c,
            "schedule-questions",
            W::Questions.text(l),
            vec![
                status(
                    c,
                    "schedule-questions-hint",
                    W::QuestionsHint.text(l).to_owned(),
                ),
                not_offered(
                    c,
                    "schedule-answer",
                    W::Answer.text(l),
                    W::AnswerNotOffered.text(l),
                ),
            ],
        ),
        section(
            c,
            "schedule-proposals",
            W::Proposals.text(l),
            vec![
                status(
                    c,
                    "schedule-proposals-hint",
                    W::ProposalsHint.text(l).to_owned(),
                ),
                not_offered(
                    c,
                    "schedule-proposal",
                    W::Review.text(l),
                    W::ProposalNotOffered.text(l),
                ),
            ],
        ),
        section(
            c,
            "schedule-manage",
            W::Manage.text(l),
            vec![
                not_offered(
                    c,
                    "schedule-edit",
                    W::Edit.text(l),
                    W::ManageNotOffered.text(l),
                ),
                not_offered(
                    c,
                    "schedule-delete",
                    W::Delete.text(l),
                    W::ManageNotOffered.text(l),
                ),
            ],
        ),
    ]
}

// Why: the page's title for the header: the schedule's name while it is
// listed, else the word for a schedule.
pub(crate) fn title(s: &PhoneState, id: &ScheduledJobId) -> String {
    s.schedules.row(id).map_or_else(
        || W::Title.text(s.locale).to_owned(),
        |row| row.name.clone(),
    )
}

pub(super) fn detail(c: &Ctx<'_>, s: &PhoneState, id: &ScheduledJobId) -> El {
    let l = s.locale;
    let Some(schedule) = s.schedules.row(id) else {
        let gone = Empty {
            what: "schedule",
            title: W::Gone.text(l),
            next: W::GoneNext.text(l),
            leading: None,
        };
        return grouped_page(
            c,
            s,
            "schedule",
            W::Title.text(l),
            vec![empty_line(c, &gone)],
        );
    };
    let label = W::PageLabel.say(l, &[("name", schedule.name.as_str())]);
    let mut children = vec![
        facts(c, l, schedule),
        actions(c, l, schedule),
        runs(c, s, schedule),
    ];
    children.extend(offered_later(c, l));
    grouped_page(c, s, "schedule", &label, children)
}
