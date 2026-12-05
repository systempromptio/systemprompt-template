//! The effort chip's side of the host: the level chosen for each draft.
//!
//! A level is kept per conversation draft (the open session's, or the empty
//! page's), shown only while the model the draft goes to lists effort levels,
//! and dropped once the model changes to one that does not offer it, so the
//! send falls back to the model's default and carries `None`.

use std::collections::HashMap;

use systemprompt_engine::store::SessionId;
use systemprompt_models::session::run::EffortLevel;
use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::composer::ComposerState;

use super::LiveApp;

/// Each draft's chosen effort level, and whether the levels are open.
#[derive(Debug, Default)]
pub(super) struct Efforts {
    chosen: HashMap<Option<SessionId>, EffortLevel>,
    open: bool,
}

impl LiveApp {
    // Why: the model a send goes to: the one picked, else the open
    // session's own.
    fn effort_model(&self) -> Option<&str> {
        self.model.as_deref().or_else(|| {
            self.open
                .as_ref()
                .and_then(|o| o.session.as_ref())
                .and_then(|s| s.model.as_deref())
        })
    }

    fn offered_efforts(&self) -> &[EffortLevel] {
        self.effort_model()
            .and_then(|id| self.models.iter().find(|m| m.id == id))
            .map_or(&[], |m| m.effort.as_slice())
    }

    // Why: the level this draft carries, while its model still offers it.
    fn kept_effort(&self) -> Option<&EffortLevel> {
        let id = self.current().cloned();
        self.composing
            .efforts
            .chosen
            .get(&id)
            .filter(|level| self.offered_efforts().contains(level))
    }

    pub(super) fn toggle_efforts(&mut self) {
        let offered = !self.offered_efforts().is_empty();
        let open = &mut self.composing.efforts.open;
        *open = !*open && offered;
    }

    // Why: `default` is the model's own level, kept as no choice at all.
    pub(super) fn choose_effort(&mut self, level: &str) {
        let id = self.current().cloned();
        let level = EffortLevel::new(level);
        let offered = self.offered_efforts().contains(&level);
        let efforts = &mut self.composing.efforts;
        efforts.open = false;
        if level.is_default() || !offered {
            efforts.chosen.remove(&id);
        } else {
            efforts.chosen.insert(id, level);
        }
    }

    // Why: called after the model may have changed; a level the new model
    // does not offer goes, and the levels close when it offers none.
    // Why: Escape anywhere in the window closes the open levels, as it
    // closes the composer's other pickers.
    pub(super) fn escape_efforts(&mut self, key: &Key) -> bool {
        if *key != Key::Escape || !self.composing.efforts.open {
            return false;
        }
        self.composing.efforts.open = false;
        true
    }

    pub(super) fn settle_effort(&mut self) {
        if self.kept_effort().is_none() {
            let id = self.current().cloned();
            self.composing.efforts.chosen.remove(&id);
        }
        if self.offered_efforts().is_empty() {
            self.composing.efforts.open = false;
        }
    }

    // Why: the level the send carries, `None` for the model's default.
    pub(super) fn sent_effort(&mut self) -> Option<EffortLevel> {
        self.settle_effort();
        self.kept_effort().cloned()
    }

    pub(super) fn effort_chip(&self, chips: &mut ComposerState) {
        chips.efforts = self.offered_efforts().to_vec();
        chips.effort = self.kept_effort().cloned();
        chips.picking_effort = self.composing.efforts.open && !chips.efforts.is_empty();
    }
}
