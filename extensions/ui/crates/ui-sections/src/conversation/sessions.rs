//! The session list: the rows last read, which of them a change is in
//! flight for, and the rows a search keeps, grouped by day.

use super::model::{Day, SessionRow};
use super::problem::ConversationProblem;
use super::state::Ticket;
use crate::row::RowRef;

/// The list as the host last read it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionsHeard {
    pub rows: Vec<SessionRow>,
    // Why: the rows are the archived conversations.
    pub archived: bool,
    pub more: bool,
}

/// What a change in flight did to the list, so a refusal puts it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    Title { row: RowRef, was: String },
    Row { at: usize, row: SessionRow },
}

/// One change sent and not yet answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changing {
    pub ticket: Ticket,
    pub row: RowRef,
    pub undo: Undo,
}

/// The session list.
#[derive(Debug, Clone, Default)]
pub struct SessionList {
    // Why: `None` until the host's first read answers.
    pub rows: Option<Vec<SessionRow>>,
    pub archived: bool,
    pub more: bool,
    pub read_failed: Option<ConversationProblem>,
    pub changing: Vec<Changing>,
}

impl SessionList {
    #[must_use]
    pub fn row(&self, id: &RowRef) -> Option<&SessionRow> {
        self.rows.as_ref()?.iter().find(|row| &row.id == id)
    }

    #[must_use]
    pub fn is_changing(&self, id: &RowRef) -> bool {
        self.changing.iter().any(|change| &change.row == id)
    }

    // Why: the rows a search keeps: those whose title or agent holds the
    // query, whatever its case. An empty query keeps every row.
    #[must_use]
    pub fn matching(&self, query: &str) -> Vec<&SessionRow> {
        let needle = query.trim().to_lowercase();
        self.rows
            .iter()
            .flatten()
            .filter(|row| {
                needle.is_empty()
                    || row.title.to_lowercase().contains(&needle)
                    || row.agent.to_lowercase().contains(&needle)
            })
            .collect()
    }

    // Why: rows already newest first, split where the day changes, so each
    // day is listed once and in order.
    #[must_use]
    pub fn grouped(&self, query: &str) -> Vec<(Day, Vec<&SessionRow>)> {
        let mut groups: Vec<(Day, Vec<&SessionRow>)> = Vec::new();
        for row in self.matching(query) {
            match groups.last_mut() {
                Some((day, held)) if *day == row.day => held.push(row),
                _ => groups.push((row.day, vec![row])),
            }
        }
        groups
    }

    pub(super) fn undo(&mut self, undo: Undo) {
        let Some(rows) = self.rows.as_mut() else {
            return;
        };
        match undo {
            Undo::Title { row, was } => {
                if let Some(found) = rows.iter_mut().find(|r| r.id == row) {
                    found.title = was;
                }
            },
            Undo::Row { at, row } => {
                if rows.iter().all(|r| r.id != row.id) {
                    rows.insert(at.min(rows.len()), row);
                }
            },
        }
    }
}
