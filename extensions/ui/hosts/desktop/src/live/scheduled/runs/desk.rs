//! The runs views' state and what each press and each farm answer does to it.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use systemprompt_routines::farm::{FarmRunEventKind, FarmTask};
use systemprompt_routines::model::RunId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::scheduled::runs::{
    RunAction, RunViewIntent, RunViewModel, RunsPanelIntent, RunsPanelModel, RunsScope,
};

use super::map::{facts_of, row_of};
use super::{POLL_IDLE, POLL_LIVE, RunRead, RunsEffect, RunsEvent};

/// The run viewer and the runs panel with every farm task seen.
#[derive(Debug, Default)]
pub struct RunsDesk {
    pub view: RunViewModel,
    pub panel: RunsPanelModel,
    pub reply: TextEdit,
    pub tasks: BTreeMap<RunId, FarmTask>,
    pub open: Option<RunId>,
    read: Option<RunRead>,
    polling: bool,
    // Why: one timer at a time, however many polls answer.
    waking: bool,
}

impl RunsDesk {
    pub const fn set_locale(&mut self, locale: Locale) {
        self.view.locale = locale;
        self.panel.locale = locale;
    }

    // Why: the first poll; every answer asks for the next one.
    pub fn start(&mut self) -> Vec<RunsEffect> {
        if self.polling {
            return Vec::new();
        }
        self.polling = true;
        self.panel.load = PageLoad::Loading;
        vec![RunsEffect::Poll]
    }

    pub fn open_run(&mut self, id: RunId) -> Vec<RunsEffect> {
        self.open = Some(id.clone());
        self.read = None;
        self.reply = TextEdit::default();
        self.view = RunViewModel {
            locale: self.view.locale,
            ..RunViewModel::default()
        };
        vec![RunsEffect::Read(id)]
    }

    pub fn show_routine(&mut self, routine: Option<String>, now: DateTime<Utc>) {
        self.panel.scope = if routine.is_some() {
            RunsScope::Routine
        } else {
            RunsScope::Every
        };
        self.panel.routine = routine;
        self.list(now);
    }

    fn open_task(&self) -> Option<&FarmTask> {
        self.open.as_ref().and_then(|id| self.tasks.get(id))
    }

    fn busy(&mut self, action: RunAction, effect: RunsEffect) -> Vec<RunsEffect> {
        self.view.busy = Some(action);
        self.view.fault = None;
        vec![effect]
    }

    pub fn on_view(&mut self, intent: RunViewIntent) -> Vec<RunsEffect> {
        let Some(task) = self.open_task().cloned() else {
            return Vec::new();
        };
        let id = task.task_id.clone();
        match intent {
            RunViewIntent::Back => {
                self.open = None;
                self.read = None;
                self.view.run = None;
                Vec::new()
            },
            RunViewIntent::Cancel => self.busy(RunAction::Cancel, RunsEffect::Cancel(id)),
            RunViewIntent::Rerun => self.busy(RunAction::Rerun, RunsEffect::Rerun(Box::new(task))),
            RunViewIntent::Answer(index) => {
                let choice = task
                    .question
                    .as_ref()
                    .and_then(|asked| asked.options.as_ref()?.get(index).cloned());
                choice.map_or_else(Vec::new, |text| self.answer(&task, text))
            },
            RunViewIntent::SendReply => self.send_reply(task),
            RunViewIntent::ToggleLog => {
                self.view.log_open = !self.view.log_open;
                Vec::new()
            },
            RunViewIntent::OpenChat => task
                .session_ref
                .map(|chat| vec![RunsEffect::OpenChat(chat)])
                .unwrap_or_default(),
            RunViewIntent::Retry => vec![RunsEffect::Read(id)],
            RunViewIntent::AskAccess => Vec::new(),
        }
    }

    fn answer(&mut self, task: &FarmTask, text: String) -> Vec<RunsEffect> {
        let Some(asked) = task.question.as_ref() else {
            return Vec::new();
        };
        let effect = RunsEffect::Answer {
            task: task.task_id.clone(),
            seq: asked.seq,
            text,
        };
        self.busy(RunAction::Answer, effect)
    }

    fn send_reply(&mut self, task: FarmTask) -> Vec<RunsEffect> {
        let text = self.reply.text.trim().to_owned();
        if text.is_empty() {
            return Vec::new();
        }
        if task.question.is_some() {
            return self.answer(&task, text);
        }
        let effect = RunsEffect::Reply {
            parent: Box::new(task),
            text,
        };
        self.busy(RunAction::Reply, effect)
    }

    pub fn on_panel(&mut self, intent: RunsPanelIntent, now: DateTime<Utc>) -> Vec<RunsEffect> {
        match intent {
            RunsPanelIntent::Open(row) => RunId::try_new(row.0)
                .map(|id| self.open_run(id))
                .unwrap_or_default(),
            RunsPanelIntent::Filter(filter) => {
                self.panel.filter = filter;
                self.list(now);
                Vec::new()
            },
            RunsPanelIntent::Scope(scope) => {
                self.panel.scope = scope;
                self.list(now);
                Vec::new()
            },
            RunsPanelIntent::More | RunsPanelIntent::AskAccess => Vec::new(),
            RunsPanelIntent::Refresh => {
                self.panel.load = PageLoad::Loading;
                vec![RunsEffect::Poll]
            },
        }
    }

    fn list(&mut self, now: DateTime<Utc>) {
        let panel = &self.panel;
        let mut tasks: Vec<&FarmTask> = self.tasks.values().collect();
        tasks.sort_by_key(|task| std::cmp::Reverse(task.created_at.or(task.started_at)));
        let rows: Vec<_> = tasks
            .into_iter()
            .map(|task| row_of(task, now))
            .filter(|row| panel.filter.admits(row.state))
            .filter(|row| match (panel.scope, &panel.routine) {
                (RunsScope::Routine, Some(routine)) => row.routine.as_ref() == Some(routine),
                _ => true,
            })
            .collect();
        self.panel.load = if rows.is_empty() {
            PageLoad::Empty
        } else {
            PageLoad::Ready
        };
        self.panel.runs = rows;
    }

    fn next_poll(&mut self) -> Vec<RunsEffect> {
        if !self.polling || self.waking {
            return Vec::new();
        }
        self.waking = true;
        let live = self.tasks.values().any(|task| task.phase().is_going());
        vec![RunsEffect::Wake(if live { POLL_LIVE } else { POLL_IDLE })]
    }

    fn reshow(&mut self, now: DateTime<Utc>) {
        if let (Some(read), Some(id)) = (self.read.as_mut(), self.open.as_ref())
            && let Some(task) = self.tasks.get(id)
        {
            read.task = task.clone();
            self.view.run = Some(facts_of(read, now));
        }
    }

    pub fn on_event(&mut self, event: RunsEvent, now: DateTime<Utc>) -> Vec<RunsEffect> {
        match event {
            RunsEvent::Polled(Ok(events)) => {
                let mut out = Vec::new();
                for event in events {
                    let finished = event.kind == FarmRunEventKind::Finished;
                    if finished && self.open.as_ref() == Some(&event.task.task_id) {
                        out.push(RunsEffect::Read(event.task.task_id.clone()));
                    }
                    self.tasks.insert(event.task.task_id.clone(), event.task);
                }
                self.list(now);
                self.reshow(now);
                out.extend(self.next_poll());
                out
            },
            RunsEvent::Polled(Err(cause)) => {
                self.panel.load = PageLoad::Failed {
                    cause: cause.to_string(),
                };
                self.next_poll()
            },
            RunsEvent::Read(id, result) => {
                self.read_answered(&id, result.map(|read| *read), now);
                Vec::new()
            },
            RunsEvent::Done {
                task,
                action,
                result,
            } => self.done(&task, action, result),
            RunsEvent::Due => {
                self.waking = false;
                vec![RunsEffect::Poll]
            },
        }
    }

    fn read_answered(
        &mut self,
        id: &RunId,
        result: Result<RunRead, std::sync::Arc<systemprompt_routines::farm::FarmError>>,
        now: DateTime<Utc>,
    ) {
        if self.open.as_ref() != Some(id) {
            return;
        }
        match result {
            Ok(read) => {
                self.tasks.insert(id.clone(), read.task.clone());
                self.view.run = Some(facts_of(&read, now));
                self.view.load = PageLoad::Ready;
                self.read = Some(read);
            },
            Err(cause) => {
                self.view.load = PageLoad::Failed {
                    cause: cause.to_string(),
                };
            },
        }
    }

    fn done(
        &mut self,
        task: &RunId,
        action: RunAction,
        result: Result<Option<RunId>, std::sync::Arc<systemprompt_routines::farm::FarmError>>,
    ) -> Vec<RunsEffect> {
        self.view.busy = None;
        match result {
            Ok(launched) => {
                if matches!(action, RunAction::Answer | RunAction::Reply) {
                    self.reply = TextEdit::default();
                }
                let mut out = vec![RunsEffect::Poll];
                match launched {
                    Some(run) => out.extend(self.open_run(run)),
                    None => out.push(RunsEffect::Read(task.clone())),
                }
                out
            },
            Err(cause) => {
                self.view.fault = Some(cause.to_string());
                Vec::new()
            },
        }
    }
}
