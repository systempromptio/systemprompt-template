//! A section's one create action, as a plus in the bar's trailing end: a new
//! schedule, a new fact, something new in the Drive, a run to start. Each
//! section is told the host's bar holds it (`PageChrome::Host`), so its page
//! draws no button of its own, and the plus is there only while the section
//! takes something new.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_sections::brain::{BrainIntent, Over};
use systemprompt_ui_sections::drive::DriveIntent;
use systemprompt_ui_sections::scheduled::ScheduledIntent;
use systemprompt_ui_views::brain::compact::forms::over_title;
use systemprompt_ui_views::drive::section::DriveWords;

use super::Ctx;
use super::scheduled::words::ScheduledPhoneWords;
use super::words::ShellWords;
use crate::route::Screen;
use crate::state::PhoneState;

pub const CREATE_KEY: &str = "page-create";

/// What the plus makes on a section's root page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Create {
    Schedule,
    Fact,
    InDrive,
    Run,
}

impl Create {
    fn of(s: &PhoneState, screen: &Screen) -> Option<Self> {
        match screen {
            Screen::Schedules => Some(Self::Schedule),
            Screen::Brain if s.brain.takes_new() => Some(Self::Fact),
            Screen::Documents if s.drive.takes_new() && !s.drive.is_selecting() => {
                Some(Self::InDrive)
            },
            Screen::Runs if s.runs.start_blocked.is_none() => Some(Self::Run),
            _ => None,
        }
    }

    fn words(self, s: &PhoneState) -> &'static str {
        match self {
            Self::Schedule => ScheduledPhoneWords::NewSchedule.text(s.locale),
            Self::Fact => over_title(Over::Enter, s.brain.locale),
            Self::InDrive => DriveWords::New.text(s.drive.locale),
            Self::Run => ShellWords::StartRun.text(s.locale),
        }
    }

    fn press(self, s: &mut PhoneState) {
        match self {
            Self::Schedule => s.scheduled_intent(ScheduledIntent::NewTask),
            Self::Fact => s.brain_intent(BrainIntent::AddFact),
            Self::InDrive => s.drive_intent(DriveIntent::AskCreate),
            Self::Run => s.open_start(),
        }
    }
}

pub(super) fn create(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> Option<El> {
    let create = Create::of(s, screen)?;
    let button = IconButtonProps::new(CREATE_KEY, &glyphs::PLUS, create.words(s))
        .kind(IconButtonKind::Ghost)
        .size(super::control(c.size))
        .view(c.t, move |s: &mut PhoneState| create.press(s));
    Some(super::touch(button, c))
}
