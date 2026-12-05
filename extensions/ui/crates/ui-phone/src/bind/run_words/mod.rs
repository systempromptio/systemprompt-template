//! A run's state, its mode and the kind of each line of its log, worded in
//! each language, so the rows the adapters build carry no English of their
//! own.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum RunWords {
        Running,
        WaitingApproval,
        Idle,
        Offline,
        Completed,
        Failed,
        Cancelled,
        Released,
        ModeLocal,
        ModeSandboxed,
        ModeRemote,
        Started,
        Finished,
        Error,
        Step,
        Message,
        Tool,
        State,
        Event,
    }
}

impl Catalogue for RunWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
