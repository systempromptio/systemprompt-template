//! How the updater moves: a scheduled or manual check, what the check found,
//! the download's progress and outcome, the install's, and the marker the last
//! install left.
//!
//! Each step that fails goes back to the phase it started from with its cause
//! in `error`; a manual check reports its outcome in a toast while the flyout
//! is closed.

use chrono::Utc;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::frame::WhatsNew;
use systemprompt_update::{ReleaseManifest, UpdatePhase};

use super::super::toasts::UpdateAction;
use super::super::toasts::words::HostWords;
use super::super::{Effect, LiveApp};
use super::{
    CHECK_EVERY, Checked, Disabled, FIRST_CHECK, Failure, Marker, UpdateEffect, UpdateEvent,
    describe,
};
use systemprompt_ui_views::components::locale::Catalogue;

fn available(manifest: &ReleaseManifest) -> UpdatePhase {
    UpdatePhase::Available {
        version: manifest.version.clone(),
        notes_url: manifest.notes_url.clone(),
        notes: manifest.notes.clone(),
    }
}

impl LiveApp {
    #[must_use]
    pub const fn update_enabled(&self) -> bool {
        self.update.policy.off.is_none()
    }

    pub(in super::super) fn update_signed_in(&mut self) {
        if self.update_enabled() {
            self.arm_update(FIRST_CHECK);
        }
    }

    fn arm_update(&mut self, after: std::time::Duration) {
        self.update.round += 1;
        let round = self.update.round;
        self.push(Effect::Update(UpdateEffect::Wake { round, after }));
    }

    pub(in super::super) fn update_off(&mut self, why: Disabled) {
        self.update.policy.off = Some(why);
        self.update.phase = UpdatePhase::Disabled;
        self.update.settled = UpdatePhase::Disabled;
        self.update.manual = false;
    }

    // Why: a check needs an enabled build, someone signed in and a phase
    // that is not already busy; a manual one that cannot run says why.
    pub(in super::super) fn check_for_updates(&mut self, manual: bool) {
        if !self.update_enabled() {
            if manual {
                let why = self.update.policy.off.map_or("", Disabled::reason);
                self.update_toast(
                    Tone::Info,
                    HostWords::UpdateCheckFailed.text(self.locale),
                    Some(why.to_owned()),
                    None,
                );
            }
            return;
        }
        if self.needs_sign_in() {
            return;
        }
        if !self.update.phase.can_check() {
            return;
        }
        self.update.manual |= manual;
        self.update.settled = self.update.phase.clone();
        self.update.phase = UpdatePhase::Checking;
        self.push(Effect::Update(UpdateEffect::Check { fresh: manual }));
    }

    pub(in super::super) fn start_download(&mut self) {
        let Some(manifest) = self.update.manifest.clone() else {
            return;
        };
        if !self.update.phase.can_install() {
            return;
        }
        let cancel = systemprompt_update::Cancel::new();
        self.update.cancel = Some(cancel.clone());
        self.update.settled = self.update.phase.clone();
        self.update.error = None;
        self.update.phase = UpdatePhase::Downloading {
            version: manifest.version.clone(),
            received: 0,
            total: manifest.size,
        };
        self.push(Effect::Update(UpdateEffect::Download { manifest, cancel }));
    }

    pub(in super::super) fn on_update(&mut self, event: UpdateEvent) {
        match event {
            UpdateEvent::Due(round) => {
                if round == self.update.round && self.update_enabled() {
                    self.check_for_updates(false);
                    self.arm_update(CHECK_EVERY);
                }
            },
            UpdateEvent::Marker(marker) => self.on_marker(marker),
            UpdateEvent::Checked(result) => self.on_checked(result),
            UpdateEvent::Progress(progress) => {
                if let UpdatePhase::Downloading { version, .. } = &self.update.phase {
                    let version = version.clone();
                    self.update.phase = UpdatePhase::downloading(&version, progress);
                }
            },
            UpdateEvent::Downloaded(result) => self.on_downloaded(result),
            UpdateEvent::Installed(Ok(())) => {
                super::super::platform_requests::quitting(self);
                self.push(Effect::Quit);
            },
            UpdateEvent::Installed(Err(failure)) => {
                self.update.phase = self.update.settled.clone();
                self.update_failed(
                    HostWords::UpdateInstallFailed.text(self.locale),
                    &failure,
                    Some(UpdateAction::Restart),
                );
                if self.update.flow.quitting {
                    self.push(Effect::Quit);
                } else {
                    self.prompt_restart_failed();
                }
            },
            UpdateEvent::InstallId(id) => self.set_install_id(&id),
            UpdateEvent::Remind(round) => self.prompt_remind(round),
        }
    }

    fn on_checked(&mut self, result: Result<Checked, Failure>) {
        self.update.checked_at = Some(Utc::now());
        let checked = match result {
            Ok(checked) => checked,
            Err(Failure::Off(why)) if !why.transient() => return self.update_off(why),
            Err(failure) => {
                self.update.phase = match &self.update.settled {
                    UpdatePhase::Unknown | UpdatePhase::Checking => UpdatePhase::Failed {
                        message: describe(&failure),
                    },
                    settled => settled.clone(),
                };
                return self.update_failed(
                    HostWords::UpdateCheckFailed.text(self.locale),
                    &failure,
                    Some(UpdateAction::Retry),
                );
            },
        };
        self.update.error = None;
        if !self.admitted(&checked) {
            self.update.phase = self.held_phase();
            self.update.manifest = Some(checked.manifest);
            return self.manual_outcome(HostWords::UpToDate.text(self.locale), None, None);
        }
        let found = UpdatePhase::checked(&checked.status, &checked.manifest);
        self.update.phase = match &checked.staged {
            Some(_) => UpdatePhase::Ready {
                version: checked.manifest.version.clone(),
            },
            None => self.update.settled.after_check(found),
        };
        if checked.staged.is_some() {
            self.update.staged = checked.staged;
        }
        let version = checked.manifest.version.clone();
        self.update.manifest = Some(checked.manifest);
        match &self.update.phase {
            UpdatePhase::Available { .. }
                if self.update.saved.auto_download || self.update.rollout.required =>
            {
                self.start_download();
            },
            UpdatePhase::Available { .. } => {
                let words =
                    HostWords::VersionAvailable.say(self.locale, &[("version", version.as_str())]);
                self.manual_outcome(&words, None, Some(UpdateAction::Download));
            },
            UpdatePhase::Ready { .. } => self.ready_outcome(&version),
            _ => {
                let current = HostWords::VersionCurrent.say(
                    self.locale,
                    &[("version", self.update.policy.version.as_str())],
                );
                self.manual_outcome(HostWords::UpToDate.text(self.locale), Some(current), None);
            },
        }
    }

    fn on_downloaded(&mut self, result: Result<std::path::PathBuf, Failure>) {
        self.update.cancel = None;
        let Some(manifest) = self.update.manifest.clone() else {
            return;
        };
        match result {
            Ok(artifact) => {
                self.update.staged = Some(artifact);
                self.update.phase = UpdatePhase::Ready {
                    version: manifest.version.clone(),
                };
                self.ready_outcome(&manifest.version);
            },
            Err(Failure::Cancelled) => {
                self.update.phase = available(&manifest);
                self.update.manual = false;
            },
            Err(failure) => {
                self.update.phase = available(&manifest);
                self.update_failed(
                    HostWords::UpdateDownloadFailed.text(self.locale),
                    &failure,
                    Some(UpdateAction::Download),
                );
            },
        }
    }

    fn ready_outcome(&mut self, version: &str) {
        let words = HostWords::VersionReady.say(self.locale, &[("version", version)]);
        self.manual_outcome(&words, None, Some(UpdateAction::Restart));
        self.prompt_ready(version);
    }

    // Why: a manual check's outcome is news only while the flyout, which
    // shows it, is closed.
    fn manual_outcome(&mut self, title: &str, words: Option<String>, action: Option<UpdateAction>) {
        if std::mem::take(&mut self.update.manual) && !self.update.flyout {
            self.update_toast(Tone::Success, title, words, action);
        }
    }

    fn update_failed(&mut self, title: &str, failure: &Failure, action: Option<UpdateAction>) {
        let cause = describe(failure);
        self.update.error = Some(cause.clone());
        if std::mem::take(&mut self.update.manual) && !self.update.flyout {
            self.update_toast(Tone::Danger, title, Some(cause), action);
        }
    }

    fn update_toast(
        &mut self,
        tone: Tone,
        title: &str,
        cause: Option<String>,
        action: Option<UpdateAction>,
    ) {
        let mut spec = ToastSpec::new(tone, title);
        if let Some(cause) = cause.filter(|c| !c.is_empty()) {
            spec = spec.description(cause);
        }
        self.toast_update(spec, action);
    }

    // Why: the launch after an update says so once, shows the notes kept
    // for it while the person wants them, and remembers the version seen.
    fn on_marker(&mut self, marker: Option<Marker>) {
        let running = self.update.policy.version.clone();
        let first = self.update.saved.last_seen.as_deref() != Some(running.as_str());
        if let Some(marker) = marker {
            if marker.ok {
                let words =
                    HostWords::UpdatedTo.say(self.locale, &[("version", marker.version.as_str())]);
                self.update_toast(Tone::Success, &words, None, None);
                if first && self.update.saved.release_notes {
                    self.update.whats_new = marker.notes.map(|notes| WhatsNew {
                        version: marker.version,
                        notes,
                    });
                }
            } else {
                let cause = marker.cause.unwrap_or_default();
                self.update.phase = UpdatePhase::Failed {
                    message: cause.clone(),
                };
                self.update.settled = self.update.phase.clone();
                self.update_toast(
                    Tone::Danger,
                    HostWords::UpdateInstallFailed.text(self.locale),
                    Some(cause),
                    Some(UpdateAction::Retry),
                );
            }
        }
        if first {
            self.update.saved.last_seen = Some(running);
            self.push(Effect::SavePrefs(self.prefs()));
        }
    }
}
