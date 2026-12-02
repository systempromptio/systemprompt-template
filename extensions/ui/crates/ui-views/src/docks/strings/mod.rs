//! Every word the docks show, one table per language, so the view bodies hold
//! none.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// The words the docks draw.
    pub(crate) enum DockWords {
        Dock,
        Question,
        Answer,
        NextQuestion,
        Skip,
        Sending,
        Skipping,
        OwnAnswer,
        OwnPlaceholder,
        Options,
        Offline,
        RefusedTitle,
        NextAnswer,
        Show,
        BringForward,
        Hide,
        Unhide,
        Focus,
        ApproveHead,
        DenyHead,
        PermissionTitle,
        Deny,
        DenyWithReason,
        AllowOnce,
        AllowAlways,
        ConfirmAlways,
        Cancel,
        Back,
        Reason,
        ReasonPlaceholder,
        Queued,
        NextApproval,
        Previous,
        Next,
        PreviousNamed,
        NextNamed,
        Expand,
        Collapse,
        ToggleExpand,
        SignInTitle,
        SignIn,
        SignInBody,
        SignInBodyNamed,
        OfflineTitle,
        OfflineSaved,
        OfflineUnsaved,
        QueuedOne,
        QueuedOther,
        LoweredOffline,
        LoweredQueued,
        KeepWriting,
        Retry,
        Retrying,
        RetryConnection,
        RetrySend,
        SendFailedTitle,
        NextSend,
        EditDraft,
        Discard,
        DiscardDraft,
        ReviewTitle,
        Reverted,
        Restore,
        Restoring,
        NextRestore,
        SignInPalette,
        EditDraftPalette,
        RestorePalette,
        SkipPalette,
        WidenPalette,
        ReasonPalette,
        AllowNamed,
        DenyNamed,
        AlwaysNamed,
        Widens,
        Rule,
        QuestionOf,
        Place,
        AnnounceApproval,
        AnnounceQuestion,
        AnnounceNotice,
        AnnouncePlace,
    }
}

impl Catalogue for DockWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) fn sign_in_body(locale: Locale, instance: Option<&str>) -> String {
    instance.map_or_else(
        || DockWords::SignInBody.text(locale).to_owned(),
        |name| DockWords::SignInBodyNamed.say(locale, &[("name", name)]),
    )
}

#[must_use]
pub(crate) fn queued_actions(locale: Locale, n: usize) -> Option<String> {
    let plural = Plural::new(DockWords::QueuedOne, DockWords::QueuedOther);
    (n > 0).then(|| plural.say(locale, n as u64, &[]))
}

#[must_use]
pub(crate) fn lowered_offline(locale: Locale, queued: usize) -> String {
    match queued {
        0 => DockWords::LoweredOffline.text(locale).to_owned(),
        n => DockWords::LoweredQueued.say(locale, &[("count", &n.to_string())]),
    }
}

// Why: the held request's place in the queue, from 1.
#[must_use]
pub(crate) fn place(locale: Locale, at: usize, total: usize) -> String {
    DockWords::Place.say(
        locale,
        &[("at", &at.to_string()), ("total", &total.to_string())],
    )
}

// Why: a new head announces with its place, so a person who hears it
// knows how many more wait.
#[must_use]
pub(crate) fn announce_place(locale: Locale, words: &str, at: usize, total: usize) -> String {
    if total > 1 {
        let place = place(locale, at, total);
        DockWords::AnnouncePlace.say(locale, &[("words", words), ("place", &place)])
    } else {
        words.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::DockWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<DockWords>();
    }
}
