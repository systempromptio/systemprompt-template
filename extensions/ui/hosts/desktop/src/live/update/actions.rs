//! The update's presses: the frame's update intents from the status flyout, the
//! palette, the menu bar and Settings;
//!
//! the two Settings switches, each saved with the window's preferences; the
//! status flyout opened and closed; and What's New's answers.

use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::frame::{FrameIntent, WhatsNew};
use systemprompt_update::UpdatePhase;

use super::super::{Effect, LiveApp};
use super::UpdateEffect;

impl LiveApp {
    // Why: the update intents; any other intent is not the updater's.
    pub(in super::super) fn update_intent(&mut self, intent: &FrameIntent) {
        match intent {
            FrameIntent::CheckForUpdates => self.check_for_updates(true),
            FrameIntent::UpdateDownload => self.start_download(),
            FrameIntent::UpdateCancel => {
                if let Some(cancel) = self.update.cancel.clone() {
                    self.push(Effect::Update(UpdateEffect::Cancel(cancel)));
                }
            },
            FrameIntent::UpdateRestart => self.restart_now(),
            FrameIntent::UpdateLater => {
                self.update.snoozed = true;
                self.update.flyout = false;
            },
            FrameIntent::ShowReleaseNotes => self.show_release_notes(),
            _ => {},
        }
    }

    pub(in super::super) const fn toggle_status_flyout(&mut self) {
        self.update.flyout = !self.update.flyout;
    }

    // Why: a ready update installs from its verified download; the notes go
    // to disk first so the launch on the new version can show them.
    pub(super) fn restart_to_update(&mut self) -> bool {
        let (Some(artifact), Some(manifest)) =
            (self.update.staged.clone(), self.update.manifest.clone())
        else {
            return false;
        };
        if !self.update.phase.can_restart() {
            return false;
        }
        self.update.settled = self.update.phase.clone();
        self.update.error = None;
        self.update.flyout = false;
        self.update.phase = UpdatePhase::Installing {
            version: manifest.version.clone(),
        };
        self.push(Effect::Update(UpdateEffect::Install { artifact, manifest }));
        true
    }

    fn show_release_notes(&mut self) {
        let Some(manifest) = self.update.manifest.as_ref() else {
            return;
        };
        self.update.flyout = false;
        if let Some(notes) = manifest.notes.clone() {
            self.update.whats_new = Some(WhatsNew {
                version: manifest.version.clone(),
                notes,
            });
        } else if let Some(url) = manifest.notes_url.clone() {
            self.push(Effect::Update(UpdateEffect::OpenNotes(url)));
        }
    }

    pub fn set_auto_download(&mut self, on: bool) {
        self.update.saved.auto_download = on;
        self.push(Effect::SavePrefs(self.prefs()));
        if on {
            self.start_download();
        }
    }

    pub fn set_release_notes(&mut self, on: bool) {
        self.update.saved.release_notes = on;
        self.push(Effect::SavePrefs(self.prefs()));
    }

    pub const fn close_status_flyout(&mut self) {
        self.update.flyout = false;
    }

    // Why: the flyout's own controls give way under the press that changed
    // them (Check for updates becomes Restart), so focus can be outside it;
    // Escape anywhere in the window still closes it, as a Windows flyout does.
    pub fn escape_status_flyout(&mut self, key: &Key) -> bool {
        if *key != Key::Escape || !self.update.flyout {
            return false;
        }
        self.update.flyout = false;
        true
    }

    pub fn whats_new_done(&mut self) {
        self.update.whats_new = None;
    }

    pub fn whats_new_mute(&mut self) {
        self.update.whats_new = None;
        self.set_release_notes(false);
    }
}
