//! A workbook opened live from the Drive: its replica, the sheet view's
//! state and the collab session, held as one desk the window lends the view.
//!
//! Each change the grid queues is written into the replica and leaves as a
//! local update through the session; each remote update the session imports
//! is read back into the view. Copy and paste go through the window's
//! clipboard as [`SheetOut`]s.

mod book;
mod copy;
mod seat;
#[cfg(test)]
mod tests;

pub use book::{pages, write};
pub use copy::{LiveCopy, LiveCopyError, LiveCopyStep, clock};
pub use seat::{SheetSeat, pasted, sheet_intent, sheet_report, sheet_state};

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::editor::collab::{
    CollabEffect, CollabEvent, CollabJoinAnswer, CollabMode,
};
use systemprompt_ui_views::sheet::{
    SheetAccess, SheetCalcError, SheetEffect, SheetIntent, SheetReport, SheetState,
};

/// What the open workbook asks of the window: a collab effect for the
/// transport, text for the clipboard, or a clipboard read handed back
/// through [`pasted`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetOut {
    Collab(CollabEffect),
    Copy(String),
    ReadClipboard,
}

/// Why the open workbook could not take a change.
#[derive(Debug, thiserror::Error)]
pub enum SheetDeskError {
    #[error(transparent)]
    Copy(#[from] LiveCopyError),
    #[error("the workbook could not be computed: {0}")]
    Calc(#[from] SheetCalcError),
}

/// A workbook open live: its copy and the sheet view's state.
#[derive(Debug)]
pub struct SheetDesk {
    copy: LiveCopy,
    state: SheetState,
}

impl SheetDesk {
    pub fn open(
        t: &Tokens,
        locale: Locale,
        mode: CollabMode,
        seed: u64,
    ) -> Result<Self, SheetDeskError> {
        let state = SheetState::new(t, Vec::new(), SheetAccess::View, locale)?;
        Ok(Self {
            copy: LiveCopy::new(mode, seed),
            state,
        })
    }

    #[must_use]
    pub const fn state(&self) -> &SheetState {
        &self.state
    }

    pub const fn state_mut(&mut self) -> &mut SheetState {
        &mut self.state
    }

    #[must_use]
    pub const fn copy(&self) -> &LiveCopy {
        &self.copy
    }

    pub fn start(&mut self, now: u64) -> Result<Vec<SheetOut>, SheetDeskError> {
        let step = self.copy.start(now)?;
        self.settle(step)
    }

    pub fn joined(
        &mut self,
        now: u64,
        snapshot: Vec<u8>,
        peer: u64,
        answer: CollabJoinAnswer,
    ) -> Result<Vec<SheetOut>, SheetDeskError> {
        let step = self.copy.joined(now, snapshot, peer, answer)?;
        self.settle(step)
    }

    pub fn hear(&mut self, now: u64, event: CollabEvent) -> Result<Vec<SheetOut>, SheetDeskError> {
        let step = self.copy.hear(now, event)?;
        self.settle(step)
    }

    pub fn intent(
        &mut self,
        now: u64,
        intent: SheetIntent,
    ) -> Result<Vec<SheetOut>, SheetDeskError> {
        let asked = self.state.apply(intent);
        let mut out = self.flush(now)?;
        match asked {
            SheetEffect::CopyText(text) => out.push(SheetOut::Copy(text)),
            SheetEffect::ReadClipboard => out.push(SheetOut::ReadClipboard),
            // Why: core's client anchor names a node and a quote but no cell
            // range, so a comment cannot be pinned to cells from here yet.
            SheetEffect::CommentCells(range) => {
                tracing::debug!(sheet = %range.sheet, cells = %range.a1, "a cell comment is withheld");
                self.state.withhold_comment();
            },
            SheetEffect::Nothing => {},
        }
        Ok(out)
    }

    pub fn report(
        &mut self,
        now: u64,
        report: SheetReport,
    ) -> Result<Vec<SheetOut>, SheetDeskError> {
        self.state.report(report);
        self.flush(now)
    }

    pub fn paste(&mut self, now: u64, text: &str) -> Result<Vec<SheetOut>, SheetDeskError> {
        self.state.paste(text);
        self.flush(now)
    }

    // Why: an edit naming a sheet or line another person removed is skipped;
    // the workbook read back afterwards shows what the document holds.
    pub fn flush(&mut self, now: u64) -> Result<Vec<SheetOut>, SheetDeskError> {
        let edits = self.state.take_edits();
        if edits.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(replica) = self.copy.replica_mut() {
            for edit in &edits {
                if let Err(error) = write(replica, edit) {
                    tracing::warn!(%error, "a sheet edit was not written");
                }
            }
        }
        let mut step = self.copy.send(now)?;
        step.changed = true;
        self.settle(step)
    }

    fn settle(&mut self, step: LiveCopyStep) -> Result<Vec<SheetOut>, SheetDeskError> {
        if step.changed
            && let Some(replica) = self.copy.replica()
        {
            self.state.receive(pages(replica))?;
        }
        let access = if self.copy.editable() {
            SheetAccess::Edit
        } else {
            SheetAccess::View
        };
        if access != self.state.access() {
            self.state.set_access(access);
        }
        Ok(step.effects.into_iter().map(SheetOut::Collab).collect())
    }
}
