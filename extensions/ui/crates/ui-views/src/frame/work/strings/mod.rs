//! Every word the working pane, the subject chip and the proposal review
//! show, one table per language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum WorkWords {
        WorkPane,
        Back,
        Forward,
        ClosePane,
        AskAbout,
        OpenInPane,
        Empty,
        EmptyTitle,
        WorkingOn,
        ShowInPane,
        BackToConversation,
        ShowSidebar,
        HideSidebar,
        ShowPane,
        HidePane,
        ResizeSidebar,
        ResizePane,
        CmdTogglePane,
        CmdBack,
        CmdForward,
        CmdClearBinding,
        Inbox,
        Drive,
        Brain,
        Governance,
        Messages,
        Members,
        SessionDetails,
        Chat,
        Proposals,
        Reload,
        ChangedLines,
        OpenNamed,
        WorkingOnTitle,
        StopWorkingOn,
        ProposedOne,
        ProposedOther,
        AuthorAgent,
        Author,
        ChangeFrom,
        Inserted,
        Deleted,
        Unchanged,
    }
}

impl Catalogue for WorkWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

fn said(locale: Locale, key: WorkWords, name: &'static str, value: &str) -> String {
    key.say(locale, &[(name, value)])
}

#[must_use]
pub(crate) fn open_in_pane(locale: Locale, name: &str) -> String {
    said(locale, WorkWords::OpenNamed, "name", name)
}

#[must_use]
pub(crate) fn working_on(locale: Locale, title: &str) -> String {
    said(locale, WorkWords::WorkingOnTitle, "title", title)
}

#[must_use]
pub(crate) fn stop_working_on(locale: Locale, title: &str) -> String {
    said(locale, WorkWords::StopWorkingOn, "title", title)
}

#[must_use]
pub(crate) fn proposed_changes(locale: Locale, n: usize) -> String {
    systemprompt_ui_components::locale::Plural::new(
        WorkWords::ProposedOne,
        WorkWords::ProposedOther,
    )
    .say(locale, n as u64, &[])
}

// Why: who proposed a change, and when; an agent says so, so a reader
// tells an agent's edit from a person's.
#[must_use]
pub(crate) fn author(locale: Locale, name: &str, agent: bool, opened: &str) -> String {
    let key = if agent {
        WorkWords::AuthorAgent
    } else {
        WorkWords::Author
    };
    key.say(locale, &[("name", name), ("opened", opened)])
}

#[must_use]
pub(crate) fn change_from(locale: Locale, name: &str) -> String {
    said(locale, WorkWords::ChangeFrom, "name", name)
}

#[must_use]
pub(crate) fn inserted(locale: Locale, text: &str) -> String {
    said(locale, WorkWords::Inserted, "text", text)
}

#[must_use]
pub(crate) fn deleted(locale: Locale, text: &str) -> String {
    said(locale, WorkWords::Deleted, "text", text)
}

#[must_use]
pub(crate) fn unchanged(locale: Locale, text: &str) -> String {
    said(locale, WorkWords::Unchanged, "text", text)
}

#[must_use]
pub(crate) const fn english(key: WorkWords) -> &'static str {
    en::text(key)
}

#[cfg(test)]
mod tests {
    use super::WorkWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<WorkWords>();
    }
}
