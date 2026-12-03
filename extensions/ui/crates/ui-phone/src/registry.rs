//! The destination registry, `destinations.tsv`, read into the build:
//!
//! one line per route of the stack (its id, the accessible label of its entry
//! in the drawer, the screens of `extensions/mobile/shared/screens.yaml` it
//! draws) and the reserved `drawer` line naming the control that opens the
//! drawer.
//!
//! A route the drawer has no entry for (sign-in, a pushed detail) carries
//! [`NO_ENTRY`] as its label. The parity gate (`scripts/mobile/parity.py`) and
//! the device tour read the same file, so the routes and labels they use are
//! the ones the shell draws; the phone's tests hold the file to [`Screen`],
//! [`Destination::ALL`] and the drawn labels.

use crate::route::{Destination, Screen};

const REGISTRY: &str = include_str!("destinations.tsv");

pub const DRAWER: &str = "drawer";
pub const NO_ENTRY: &str = "-";

/// One line of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub route: &'static str,
    pub label: &'static str,
    pub screens: &'static str,
}

impl Entry {
    pub fn screens(self) -> impl Iterator<Item = &'static str> {
        self.screens
            .split(',')
            .map(str::trim)
            .filter(|screen| !screen.is_empty())
    }
}

fn lines() -> impl Iterator<Item = &'static str> {
    REGISTRY
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
}

// Why: a line is an entry only with exactly three tab-separated fields, so a
// stray tab or a missing one is counted by `malformed` rather than read.
fn parse(line: &'static str) -> Option<Entry> {
    let mut fields = line.split('\t');
    let entry = Entry {
        route: fields.next()?.trim(),
        label: fields.next()?.trim(),
        screens: fields.next()?.trim(),
    };
    fields.next().is_none().then_some(entry)
}

pub fn entries() -> impl Iterator<Item = Entry> {
    lines().filter_map(parse)
}

#[must_use]
pub fn malformed() -> usize {
    lines().filter(|line| parse(line).is_none()).count()
}

#[must_use]
pub fn entry(route: &str) -> Option<Entry> {
    entries().find(|entry| entry.route == route)
}

// Why: exhaustive, so a screen added to the stack does not build until it
// names its route here, and the tests then ask for its line.
#[must_use]
pub const fn route(screen: &Screen) -> &'static str {
    match screen {
        Screen::SignIn => "sign_in",
        Screen::Home => "home",
        Screen::Approvals => "approvals",
        Screen::Approval(_) => "approval",
        Screen::Runs => "runs",
        Screen::Run(_) => "run",
        Screen::StartRun => "start_run",
        Screen::Schedules => "schedules",
        Screen::NewSchedule | Screen::ScheduleCredentials => "new_schedule",
        Screen::Schedule(_) => "schedule",
        Screen::Chat => "chat",
        Screen::Inbox => "inbox",
        Screen::Notice(_) => "notice",
        Screen::Governance => "governance",
        Screen::Decision(_) => "decision",
        Screen::Brain => "brain",
        Screen::Fact(_) => "fact",
        Screen::Documents
        | Screen::Library
        | Screen::LibraryDocument(_)
        | Screen::Knowledge
        | Screen::KnowledgeDocument(_) => "documents",
        Screen::Document(_) => "document",
        Screen::Preferences | Screen::Setting(_) => "preferences",
        Screen::Remote => "remote",
    }
}

#[must_use]
pub fn of_screen(screen: &Screen) -> Option<Entry> {
    entry(route(screen))
}

#[must_use]
pub fn of_destination(destination: Destination) -> Option<Entry> {
    of_screen(&destination.screen())
}
