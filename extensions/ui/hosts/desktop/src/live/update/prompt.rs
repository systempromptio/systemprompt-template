//! The update prompt as the window drives it: core's `UpdatePrompt` told
//! when an update is ready (required by the floor or not), deferred, restarted,
//! failed or reminded, and its commands carried out.
//!
//! An announcement opens the update flow once per version and is kept with the
//! window's preferences; a timer is a reminder effect by round; a restart
//! installs the verified download; install on quit installs as the app quits.

use std::time::Duration;

use systemprompt_update::{
    Deferral, PromptCommand, PromptEvent, PromptState, UpdateInstant, UpdatePhase,
};

use super::super::{Effect, LiveApp};
use super::UpdateEffect;

// Why: a countdown redraws its seconds once a second.
const COUNTDOWN_STEP: Duration = Duration::from_secs(1);

#[must_use]
pub fn utc_offset_secs() -> i32 {
    chrono::Local::now().offset().local_minus_utc()
}

impl LiveApp {
    pub(super) fn now(&self) -> UpdateInstant {
        (self.update.clock)()
    }

    // Why: a verified download is ready; the prompt offers it, or counts
    // down to a restart when the floor requires it.
    pub(super) fn prompt_ready(&mut self, version: &str) {
        let now = self.now();
        let commands = self.update.prompt.handle(PromptEvent::Ready {
            version: version.to_owned(),
            required: self.update.rollout.required,
            now,
        });
        self.prompt_commands(commands);
    }

    pub(super) fn prompt_defer(&mut self, deferral: Deferral) {
        let now = self.now();
        let commands = self.update.prompt.handle(PromptEvent::Defer {
            deferral,
            now,
            utc_offset_secs: utc_offset_secs(),
        });
        if self.update.prompt.can_defer() {
            self.update.flow.open = false;
        }
        self.prompt_commands(commands);
    }

    pub(super) fn restart_now(&mut self) {
        let commands = self.update.prompt.handle(PromptEvent::RestartNow);
        if commands.is_empty() {
            self.restart_to_update();
            return;
        }
        self.prompt_commands(commands);
    }

    pub(super) fn prompt_restart_failed(&mut self) {
        let commands = self.update.prompt.handle(PromptEvent::RestartFailed);
        self.update.flow.restart_failed = true;
        self.update.flow.open = true;
        self.prompt_commands(commands);
    }

    pub(super) fn prompt_remind(&mut self, round: u64) {
        if round != self.update.prompt_round {
            return;
        }
        let now = self.now();
        let commands = self.update.prompt.handle(PromptEvent::Tick { now });
        if commands.is_empty()
            && let Some(left) = self.update.prompt.seconds_left(now)
        {
            self.arm_prompt(now.after(left));
        }
        self.prompt_commands(commands);
    }

    // Why: the app is quitting; true when the quit waits for an install.
    pub(super) fn prompt_quit(&mut self) -> bool {
        if self.update.flow.quitting {
            return false;
        }
        let commands = self.update.prompt.handle(PromptEvent::QuitRequested);
        let installs = commands
            .iter()
            .any(|c| matches!(c, PromptCommand::InstallOnQuit { .. }));
        self.prompt_commands(commands);
        installs && matches!(self.update.phase, UpdatePhase::Installing { .. })
    }

    fn arm_prompt(&mut self, at: UpdateInstant) {
        let now = self.now();
        let wait = Duration::from_secs(now.until(at));
        let after = match self.update.prompt.state {
            PromptState::Countdown { .. } => wait.min(COUNTDOWN_STEP),
            _ => wait,
        };
        self.update.prompt_round += 1;
        let round = self.update.prompt_round;
        self.push(Effect::Update(UpdateEffect::Remind { round, after }));
    }

    fn prompt_commands(&mut self, commands: Vec<PromptCommand>) {
        for command in commands {
            match command {
                // Why: the pill is drawn from the prompt's state each frame,
                // and the quit hook answers a quit itself (`prompt_quit`).
                PromptCommand::ShowPill { .. } | PromptCommand::HidePill | PromptCommand::Quit => {
                },
                PromptCommand::Announce { version } => {
                    self.update.flow.open = true;
                    self.update.saved.announced = Some(version);
                    self.push(Effect::SavePrefs(self.prefs()));
                },
                PromptCommand::ArmTimer { at } => self.arm_prompt(at),
                PromptCommand::Restart { .. } => self.prompt_install(),
                PromptCommand::InstallOnQuit { .. } => {
                    self.update.flow.quitting = true;
                    self.prompt_install();
                },
            }
        }
    }

    fn prompt_install(&mut self) {
        self.update.flow.restart_failed = false;
        if !self.restart_to_update() {
            let commands = self.update.prompt.handle(PromptEvent::RestartFailed);
            self.update.flow.restart_failed = true;
            self.prompt_commands(commands);
        }
    }
}
