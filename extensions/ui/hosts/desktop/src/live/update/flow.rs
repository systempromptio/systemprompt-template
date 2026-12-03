//! The update flow as the window draws and drives it.
//!
//! The pill, the flow dialog, the keep-running row and its first-close note,
//! and About's update part, each model read from the updater and the update
//! prompt; and every `UpdateFlowIntent` they send.

use systemprompt_ui_views::update::{
    KeepRunningModel, UpdateAboutModel, UpdateAboutStatus, UpdateFlowIntent, UpdateFlowModel,
    UpdateFlowStage, UpdateNotes, UpdatePillModel, UpdatePillPhase,
};
use systemprompt_update::{Deferral, PromptState, UpdatePhase};

use super::super::{Effect, LiveApp};
use super::UpdateEffect;

fn app_name() -> String {
    systemprompt_harness_brand::identity()
        .display_name()
        .to_owned()
}

fn percent(phase: &UpdatePhase) -> Option<u8> {
    phase.percent()
}

impl LiveApp {
    #[must_use]
    pub fn update_pill_model(&self) -> UpdatePillModel {
        let u = &self.update;
        let now = self.now();
        let phase = match (&u.prompt.state, &u.phase) {
            (_, UpdatePhase::Installing { version }) => UpdatePillPhase::Installing {
                version: version.clone(),
            },
            (PromptState::Countdown { version, .. }, _) => UpdatePillPhase::Required {
                version: version.clone(),
                seconds_left: u32::try_from(u.prompt.seconds_left(now).unwrap_or(0))
                    .unwrap_or(u32::MAX),
            },
            (PromptState::Offered { version } | PromptState::Deferred { version, .. }, _) => {
                if u.flow.restart_failed {
                    UpdatePillPhase::Failed {
                        version: version.clone(),
                    }
                } else {
                    UpdatePillPhase::Ready {
                        version: version.clone(),
                    }
                }
            },
            (PromptState::Idle, UpdatePhase::Downloading { version, .. }) if u.rollout.required => {
                UpdatePillPhase::Downloading {
                    version: version.clone(),
                    percent: percent(&u.phase),
                }
            },
            _ => u
                .rollout
                .held
                .clone()
                .map_or(UpdatePillPhase::Quiet, |version| UpdatePillPhase::Held {
                    version,
                }),
        };
        UpdatePillModel {
            locale: self.locale,
            phase,
        }
    }

    fn flow_stage(&self) -> UpdateFlowStage {
        let u = &self.update;
        match (&u.phase, &u.prompt.state) {
            (UpdatePhase::Installing { .. }, _) => UpdateFlowStage::Installing,
            (UpdatePhase::Downloading { .. }, _) => UpdateFlowStage::Downloading {
                percent: percent(&u.phase),
            },
            _ if u.flow.restart_failed => UpdateFlowStage::Failed {
                reason: u.error.clone().unwrap_or_default(),
            },
            (
                _,
                PromptState::Deferred {
                    deferral: Deferral::Tonight,
                    ..
                },
            ) => UpdateFlowStage::Tonight,
            (
                _,
                PromptState::Deferred {
                    deferral: Deferral::OnQuit,
                    ..
                },
            ) => UpdateFlowStage::OnQuit,
            _ => UpdateFlowStage::Ready,
        }
    }

    #[must_use]
    pub fn update_flow_model(&self) -> UpdateFlowModel {
        let u = &self.update;
        let required = u
            .prompt
            .seconds_left(self.now())
            .map(|left| u32::try_from(left).unwrap_or(u32::MAX));
        let version = u.prompt.state.version().unwrap_or_default().to_owned();
        let notes = u
            .manifest
            .as_ref()
            .and_then(|m| m.notes.as_deref())
            .map_or(UpdateNotes::Empty, |notes| {
                UpdateNotes::Ready(notes.lines().map(str::to_owned).collect())
            });
        UpdateFlowModel {
            locale: self.locale,
            open: !version.is_empty() && (u.flow.open || required.is_some()),
            version,
            current: u.policy.version.clone(),
            stage: self.flow_stage(),
            notes,
            required,
        }
    }

    #[must_use]
    pub fn keep_running_model(&self) -> KeepRunningModel {
        KeepRunningModel {
            locale: self.locale,
            app: app_name(),
            on: self.update.saved.keep_running,
            first_close: self.update.flow.close_note,
        }
    }

    #[must_use]
    pub fn update_about_model(&self) -> UpdateAboutModel {
        let u = &self.update;
        let status = match &u.phase {
            UpdatePhase::Disabled => UpdateAboutStatus::Hidden,
            UpdatePhase::Unknown => UpdateAboutStatus::Idle,
            UpdatePhase::Checking => UpdateAboutStatus::Checking,
            UpdatePhase::UpToDate { .. } => UpdateAboutStatus::Current,
            UpdatePhase::Failed { .. } => UpdateAboutStatus::Failed,
            UpdatePhase::Downloading { version, .. } => UpdateAboutStatus::Downloading {
                version: version.clone(),
            },
            UpdatePhase::Available { version, .. } => UpdateAboutStatus::Available {
                version: version.clone(),
                install: false,
            },
            UpdatePhase::Ready { version } | UpdatePhase::Installing { version } => {
                UpdateAboutStatus::Available {
                    version: version.clone(),
                    install: true,
                }
            },
        };
        UpdateAboutModel {
            locale: self.locale,
            app: app_name(),
            version: u.policy.version.clone(),
            channel: u.policy.channel.to_owned(),
            cohort: u.rollout.bucket.map(|b| cohort(b.place())),
            status,
        }
    }

    // Why: the palette lists only what the update's phase allows: the
    // choices on an offered version while it waits, Retry and the download
    // page after a failed restart, the close note's two while it shows.
    #[must_use]
    pub fn update_offers(&self, intent: &UpdateFlowIntent) -> bool {
        let u = &self.update;
        let offered = u.prompt.state.version().is_some_and(|v| !v.is_empty());
        let stage = self.flow_stage();
        let waiting = offered
            && matches!(
                stage,
                UpdateFlowStage::Ready | UpdateFlowStage::Tonight | UpdateFlowStage::OnQuit
            );
        let required = u.prompt.seconds_left(self.now()).is_some();
        let failed = matches!(stage, UpdateFlowStage::Failed { .. });
        match intent {
            UpdateFlowIntent::Open => offered && !u.flow.open,
            UpdateFlowIntent::Later | UpdateFlowIntent::Tonight | UpdateFlowIntent::OnQuit => {
                waiting && !required
            },
            UpdateFlowIntent::RestartNow => waiting,
            UpdateFlowIntent::Retry | UpdateFlowIntent::DownloadPage => failed,
            UpdateFlowIntent::Check => !matches!(
                u.phase,
                UpdatePhase::Disabled | UpdatePhase::Checking | UpdatePhase::Installing { .. }
            ),
            UpdateFlowIntent::KeepRunning | UpdateFlowIntent::QuitInstead => u.flow.close_note,
            UpdateFlowIntent::ToggleKeepRunning | UpdateFlowIntent::Support => true,
        }
    }

    pub fn update_flow_intent(&mut self, intent: UpdateFlowIntent) {
        match intent {
            UpdateFlowIntent::Open => self.update.flow.open = true,
            UpdateFlowIntent::Later => self.prompt_defer(Deferral::Later),
            UpdateFlowIntent::Tonight => self.prompt_defer(Deferral::Tonight),
            UpdateFlowIntent::OnQuit => self.prompt_defer(Deferral::OnQuit),
            UpdateFlowIntent::RestartNow | UpdateFlowIntent::Retry => self.restart_now(),
            UpdateFlowIntent::Check => self.check_for_updates(true),
            UpdateFlowIntent::DownloadPage | UpdateFlowIntent::Support => self.open_notes_page(),
            UpdateFlowIntent::ToggleKeepRunning => {
                self.update.saved.keep_running = !self.update.saved.keep_running;
                self.push(Effect::SavePrefs(self.prefs()));
            },
            UpdateFlowIntent::KeepRunning => {
                self.update.flow.close_note = false;
                self.push(Effect::Update(UpdateEffect::Hide));
            },
            UpdateFlowIntent::QuitInstead => {
                self.update.flow.close_note = false;
                self.push(Effect::Quit);
            },
        }
    }

    // Why: the feed names one page for a release, its notes; the download
    // page and support open there until the brand names its own.
    fn open_notes_page(&mut self) {
        if let Some(url) = self
            .update
            .manifest
            .as_ref()
            .and_then(|m| m.notes_url.clone())
        {
            self.push(Effect::Update(UpdateEffect::OpenNotes(url)));
        }
    }
}

// Why: the cohort is the install's place in the rollout, a share of the
// installs that reads the same in every language.
fn cohort(place: f64) -> String {
    let share = (place * 100.0).round().clamp(0.0, 100.0);
    format!("{share:.0}%")
}
