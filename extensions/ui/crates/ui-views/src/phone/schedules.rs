//! The Schedules destination at the drawer's foot: the library's schedules
//! with what the last change did, and the form that creates one. The host
//! watches the schedules while the session admits runs and puts each state
//! in through `runs_flow::receive_schedules`.

use systemprompt_mobile::Feature;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextEdit};

use super::runs_flow::on_schedules;
use super::runs_model::schedules;
use super::{Destination, PhoneShell, Route};
use crate::frame::SizeClass;
use crate::runs::{ScheduleFields, SchedulesIntent};

pub const ID: &str = "schedules";
pub const LABEL: &str = "Schedules";

fn name(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.form.name
}

fn prompt(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.form.prompt
}

fn cron(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.runs.form.cron
}

// Why: the schedules page's retry raises the page's own intent, so the
// touch table names the control that reaches it.
fn refresh(shell: &mut PhoneShell) {
    on_schedules(shell, SchedulesIntent::Refresh);
}

/// The Schedules destination, listed in `destinations::ALL` as
/// `&schedules::SCHEDULES`.
#[derive(Debug, Clone, Copy)]
pub struct Schedules;

pub static SCHEDULES: Schedules = Schedules;

impl Destination for Schedules {
    fn id(&self) -> &'static str {
        ID
    }

    fn feature(&self) -> Feature {
        Feature::Runs
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn icon(&self) -> &'static Icon {
        &glyphs::REFRESH
    }

    fn count(&self, _shell: &PhoneShell) -> Option<u64> {
        None
    }

    fn page(&self, t: &'static Tokens, shell: &PhoneShell, _route: &Route, size: SizeClass) -> El {
        let form = &shell.runs.form;
        let fields = ScheduleFields {
            name: &form.name,
            prompt: &form.prompt,
            cron: &form.cron,
            name_lens: name,
            prompt_lens: prompt,
            cron_lens: cron,
            send: on_schedules,
            retry: refresh,
        };
        crate::runs::schedules(t, &schedules(shell), &fields, size)
    }
}
