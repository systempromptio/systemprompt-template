//! A form problem in the person's language: the common fields' from the
//! form's words, an option's from the options' words.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::scheduled::form::options_words;
use crate::scheduled::form::schedule::CronFault;
use crate::scheduled::form::validate::FormProblem;
use crate::scheduled::form::words::{RoutineFormWords as W, one};

const fn cron_word(fault: CronFault) -> W {
    match fault {
        CronFault::Count => W::ErrCronCount,
        CronFault::Minute => W::ErrCronMinute,
        CronFault::Hour => W::ErrCronHour,
        CronFault::Day => W::ErrCronDay,
        CronFault::Month => W::ErrCronMonth,
        CronFault::Weekday => W::ErrCronWeekday,
        CronFault::Never => W::ErrCronNever,
    }
}

// Why: a problem in the person's language.
pub(in crate::scheduled::form) fn problem_text(locale: Locale, problem: &FormProblem) -> String {
    let word = match problem {
        FormProblem::Option(option) => return options_words::problem(locale, option),
        FormProblem::RowsRepeated(rows) => {
            return one(W::ErrRows, locale, ("rows", &rows.join(", ")));
        },
        FormProblem::CredentialsStale(names) => {
            return one(W::ErrCredentials, locale, ("names", &names.join(", ")));
        },
        FormProblem::NameRequired => W::ErrName,
        FormProblem::PromptRequired => W::ErrPrompt,
        FormProblem::AgentRequired => W::ErrAgent,
        FormProblem::Time => W::ErrTime,
        FormProblem::Days => W::ErrDays,
        FormProblem::Day => W::ErrDay,
        FormProblem::CronEmpty => W::ErrCronEmpty,
        FormProblem::Cron(fault) => cron_word(*fault),
        FormProblem::Interval => W::ErrInterval,
        FormProblem::Zone => W::ErrZone,
        FormProblem::OncePast => W::ErrOncePast,
        FormProblem::CloudUnavailable => W::ErrCloud,
        FormProblem::RowNameMissing => W::ErrRowName,
    };
    word.text(locale).to_owned()
}
