//! Closing the window with keep-running on: the app stays (in the tray where
//! the platform has one) and the first close says so in a note with Keep
//! running and Quit instead; with it off a close quits.
//!
//! A quit asks the update prompt first, so an update put off until the quit
//! installs as the app goes.

use systemprompt_ui_views::components::theme::rune::{CloseResponse, QuitResponse, Tx};

use super::super::runner::settle;
use super::super::{Effect, LiveApp};

/// What a press of the window's close button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseChoice {
    Close,
    Note,
    Quit,
}

impl LiveApp {
    pub fn close_choice(&mut self) -> CloseChoice {
        if !self.update.saved.keep_running {
            return CloseChoice::Quit;
        }
        if self.update.saved.close_noted {
            return CloseChoice::Close;
        }
        self.update.saved.close_noted = true;
        self.update.flow.close_note = true;
        self.push(Effect::SavePrefs(self.prefs()));
        CloseChoice::Note
    }

    pub fn quit_waits(&mut self) -> bool {
        self.prompt_quit()
    }
}

pub fn close_request(app: &mut LiveApp, tx: &mut Tx) -> CloseResponse {
    let choice = app.close_choice();
    settle(app);
    match choice {
        CloseChoice::Close => CloseResponse::Close,
        CloseChoice::Note => CloseResponse::Defer,
        CloseChoice::Quit => {
            tx.quit();
            CloseResponse::Close
        },
    }
}

pub fn quit_request(app: &mut LiveApp, _: &mut Tx) -> QuitResponse {
    let waits = app.quit_waits();
    settle(app);
    if waits {
        QuitResponse::Defer
    } else {
        QuitResponse::Quit
    }
}
