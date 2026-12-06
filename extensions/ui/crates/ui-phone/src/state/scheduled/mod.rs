//! The phone as Scheduled's host.
//!
//! It lends the section's state and carries each request out over the client's
//! schedules, or answers it from the snapshot it holds, or refuses it with what
//! the client cannot serve.
//!
//! A call sent to the client is awaited until the client reports it done;
//! its answer then goes back to the section. A schedule opened for an edit
//! or a copy becomes the form (`compose`). The route stack follows the
//! section's page: the list is the root, a schedule, the form and the
//! credentials are pushed over it, and back is the section's.

mod compose;
mod source;

use systemprompt_identifiers::ScheduledJobId;
use systemprompt_mobile::RunSchedulesSnapshot;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::toast::ToastSpec;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::form::{RoutineFormIntent, dispatch as form_dispatch};
use systemprompt_ui_sections::scheduled::model::RoutineState;
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledAsked, ScheduledIntent, ScheduledPage, ScheduledPort,
    ScheduledProblem, ScheduledRequest, ScheduledState, answer, dispatch, enter_at_list,
};

use super::{Intent, PhoneState};
use crate::bind::scheduled as read;
use crate::live::scheduled::{Awaited, Route, ScheduleCall, job_id, route, row_ref};
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::view::scheduled_words::ScheduledPhoneWords as W;

pub use source::ScheduledSource;

fn refuse(s: &mut PhoneState, asked: ScheduledAsked, problem: ScheduledProblem) {
    answer(s, ScheduledAnswer::Refused { asked, problem });
}

fn owner(s: &PhoneState) -> &'static str {
    W::You.text(s.locale)
}

// Why: the read answered from the snapshot held; nothing while none is.
fn reread(s: &mut PhoneState) {
    let heard = s
        .scheduled_source
        .snapshot
        .as_ref()
        .and_then(|snapshot| read::reading(snapshot, s.now, owner(s)));
    if let Some(heard) = heard {
        answer(s, heard);
    }
}

fn detail(s: &mut PhoneState, at: &RowRef) {
    let facts = s
        .scheduled_source
        .snapshot
        .as_ref()
        .and_then(|snapshot| read::facts(snapshot, at));
    match facts {
        Some(facts) => answer(s, ScheduledAnswer::Detail(Box::new(facts))),
        None => refuse(s, ScheduledAsked::Detail, ScheduledProblem::Gone),
    }
}

fn call(s: &mut PhoneState, call: ScheduleCall, awaited: Awaited) {
    let commits = matches!(
        call,
        ScheduleCall::Create(_)
            | ScheduleCall::Update(..)
            | ScheduleCall::Delete(_)
            | ScheduleCall::RunNow(_)
    );
    if commits {
        s.platform.haptic(HapticKind::Commit);
    }
    s.scheduled_source.wait(awaited);
    s.send(Intent::Schedule(call));
}

impl ScheduledPort for PhoneState {
    fn scheduled(&mut self) -> &mut ScheduledState {
        &mut self.scheduled
    }

    fn request(&mut self, request: ScheduledRequest) {
        match route(request) {
            Route::Read => reread(self),
            // Why: the poll's minute wakes the section (`follow_scheduled`).
            Route::Watch => {},
            Route::Refresh => {
                self.scheduled_source.snapshot = None;
                self.send(Intent::Refresh(Screen::Schedules));
            },
            Route::Detail(at) => detail(self, &at),
            Route::Compose => compose::fresh(self),
            Route::NoCredentials => answer(self, ScheduledAnswer::Credentials(Vec::new())),
            Route::Call(sent, awaited) => call(self, sent, awaited),
            Route::Refused(asked, problem) => refuse(self, asked, problem),
        }
    }
}

// Why: the pages over the list as the section's page names them.
fn pushed(state: &ScheduledState) -> Vec<Screen> {
    let editing = || {
        state
            .editing
            .as_ref()
            .map(|at| Screen::Schedule(job_id(at)))
    };
    match &state.page {
        ScheduledPage::Detail(at) => vec![Screen::Schedule(job_id(at))],
        ScheduledPage::Form => editing().into_iter().chain([Screen::NewSchedule]).collect(),
        ScheduledPage::Credentials => editing()
            .into_iter()
            .chain([Screen::NewSchedule, Screen::ScheduleCredentials])
            .collect(),
        ScheduledPage::List | ScheduledPage::Runs | ScheduledPage::Run | ScheduledPage::Plans => {
            Vec::new()
        },
    }
}

impl PhoneState {
    pub fn scheduled_intent(&mut self, intent: ScheduledIntent) {
        dispatch(self, intent);
        self.follow_scheduled_page();
    }

    // Why: the destination chosen: the list, read again.
    pub fn enter_schedules(&mut self) {
        let locale = self.locale;
        enter_at_list(self, locale);
    }

    pub fn open_schedule(&mut self, id: &ScheduledJobId) {
        self.scheduled_intent(ScheduledIntent::Open(row_ref(id)));
    }

    // Why: back on one of Scheduled's pushed pages is the section's: the
    // form asks before it drops what was typed, any other page leaves for
    // the one under it. False when the page on top is not Scheduled's.
    pub(super) fn scheduled_back(&mut self) -> bool {
        let pushed = matches!(
            self.routes.top(),
            Screen::Schedule(_) | Screen::NewSchedule | Screen::ScheduleCredentials
        );
        if !pushed || self.routes.root() != &Screen::Schedules {
            return false;
        }
        if self.scheduled.page == ScheduledPage::Form && self.scheduled.form.is_some() {
            form_dispatch(self, RoutineFormIntent::Cancel);
        } else {
            dispatch(self, ScheduledIntent::Back);
        }
        self.follow_scheduled_page();
        true
    }

    // Why: the route stack made to show the section's page while Scheduled
    // is the destination. True when it moved.
    fn follow_scheduled_page(&mut self) -> bool {
        if self.routes.root() != &Screen::Schedules {
            return false;
        }
        let pages = pushed(&self.scheduled);
        let shown = self.routes.depth() == pages.len() + 1
            && pages.last().is_none_or(|top| top == self.routes.top());
        if shown {
            return false;
        }
        self.routes.reset(Screen::Schedules);
        for page in pages {
            self.routes.push(page);
        }
        true
    }

    // Why: the poll's turn: the minute wakes a watching section, an open
    // form checks its moment against now and offers the agents listed
    // since it opened, and the stack follows a page a form or the
    // credentials pane changed. True when something drawn moved.
    pub(super) fn follow_scheduled(&mut self, minute_turned: bool) -> bool {
        if minute_turned && self.scheduled.watching {
            let shown = self.routes.root() == &Screen::Schedules;
            answer(self, ScheduledAnswer::Ticked { shown });
        }
        let (now, locale) = (self.now, self.locale);
        if self.scheduled.form.is_some() {
            let agents = compose::agents(self);
            if let Some(form) = self.scheduled.form.as_mut() {
                form.now = now;
                form.locale = locale;
                if form.choices.agents != agents {
                    form.choices.agents = agents;
                }
            }
        }
        self.follow_scheduled_page()
    }

    fn say_started(&mut self, id: &ScheduledJobId) {
        let Some(name) = self.scheduled.row(&row_ref(id)).map(|row| row.name.clone()) else {
            return;
        };
        let said = W::Started.say(self.locale, &[("name", &name)]);
        self.announcements.push(said.clone());
        self.overlay.toast(ToastSpec::new(Tone::Success, said));
    }

    // Why: an update keeps a schedule's pause, so the form's switch is
    // carried out after it, as the pause or the resume it asks for. A
    // schedule that paused itself is resumed only by switching it on.
    fn follow_switch(&mut self, id: &ScheduledJobId, enabled: bool) {
        let at = row_ref(id);
        let active = self
            .scheduled
            .row(&at)
            .map(|row| row.state == RoutineState::Active);
        match active {
            Some(false) if enabled => dispatch(self, ScheduledIntent::Resume(at)),
            Some(true) if !enabled => dispatch(self, ScheduledIntent::Pause(at)),
            _ => {},
        }
    }

    // Why: a snapshot from the client: each call it reports done is
    // answered (a refusal felt, a run started said), the phone goes on or
    // off line with it, and the list is read from it.
    pub(crate) fn heard_schedules(&mut self, snapshot: RunSchedulesSnapshot) {
        let done = self.scheduled_source.settle(&snapshot);
        let offline = read::offline(&snapshot);
        let change = snapshot.last_change.clone();
        self.scheduled_source.snapshot = Some(snapshot);
        for awaited in done {
            if compose::reopened(self, &awaited) {
                continue;
            }
            let heard = read::outcome(&awaited, change.as_ref());
            let kept = !matches!(heard, ScheduledAnswer::Refused { .. });
            if !kept {
                self.platform.haptic(HapticKind::Refused);
            }
            answer(self, heard);
            match awaited {
                Awaited::Run(id) if kept => self.say_started(&id),
                Awaited::Update { id, enabled, .. } if kept => self.follow_switch(&id, enabled),
                _ => {},
            }
        }
        if self.scheduled.offline == offline {
            reread(self);
        } else {
            answer(self, ScheduledAnswer::Synced { offline });
        }
        self.follow_scheduled_page();
    }
}
