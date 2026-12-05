//! The titles this phone made for conversations the instance has not named,
//! kept on the device so the drawer and home head a chat the same way after a
//! relaunch as its own page does.
//!
//! One line per conversation: its row, a tab, the title (a derived title is one
//! line and holds no tab).

use std::collections::HashMap;

use systemprompt_ui_sections::row::RowRef;

use super::PhoneState;

pub const TITLES_KEY: &str = "systemprompt.session-titles";
// Why: past this many, only the titles of the conversations listed stay.
const KEPT_TITLES: usize = 500;

fn read(kept: &str) -> HashMap<RowRef, String> {
    kept.lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(id, title)| !id.is_empty() && !title.is_empty())
        .map(|(id, title)| (RowRef(id.to_owned()), title.to_owned()))
        .collect()
}

fn written(titles: &HashMap<RowRef, String>) -> String {
    let mut lines: Vec<String> = titles
        .iter()
        .map(|(id, title)| format!("{}\t{title}", id.as_str()))
        .collect();
    lines.sort_unstable();
    lines.join("\n")
}

impl PhoneState {
    pub fn restore_titles(&mut self) {
        if let Some(kept) = self.platform.read_kept(TITLES_KEY) {
            self.conversation.sessions.derived = read(&kept);
        }
    }

    // Why: called when a transcript gave a conversation its title.
    pub fn keep_titles(&mut self) {
        let sessions = &mut self.conversation.sessions;
        if sessions.derived.len() > KEPT_TITLES
            && let Some(rows) = sessions.rows.as_ref()
        {
            sessions
                .derived
                .retain(|id, _| rows.iter().any(|row| &row.id == id));
        }
        self.platform
            .write_kept(TITLES_KEY, &written(&self.conversation.sessions.derived));
    }

    pub(super) fn forget_titles(&self) {
        self.platform.write_kept(TITLES_KEY, "");
    }
}
