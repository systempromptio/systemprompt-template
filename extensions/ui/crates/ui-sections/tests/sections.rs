// One test binary for the sections, so the recording port and the fixtures
// compile once: each section's reducer tests live in their own directory.
#![cfg(test)]

mod approvals;
mod brain;
mod conversation;
mod drive;
mod governance;
mod knowledge;
mod notifications;
mod scheduled;
mod settings;
