//! The Messages destination's words in Dutch.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Opnieuw proberen",
        BizWords::Refresh => "Vernieuwen",
        BizWords::Loading => "Laden",
        BizWords::ReadFailed => "{{what}} kon niet worden gelezen.",
        BizWords::ActionFailed => "Dat is niet opgeslagen. {{cause}}",
        BizWords::Messages => "Berichten",
        BizWords::Send => "Versturen",
        BizWords::Conversations => "Gesprekken",
        BizWords::NoConversations => "Nog geen gesprekken.",
        BizWords::NoMessages => "Nog geen berichten in dit gesprek.",
        BizWords::ComposerLabel => "Bericht",
        BizWords::Sending => "Bezig met versturen",
        BizWords::AttachOpen => "Open document bijvoegen",
        BizWords::RemoveAttachment => "{{name}} verwijderen",
        BizWords::Unread => "{{count}} ongelezen",
        BizWords::Edited => "bewerkt",
        BizWords::MessageDeleted => "Bericht verwijderd",
        BizWords::You => "Jij",
        BizWords::Attachment => "Document {{name}}",
        BizWords::BackToConversations => "Terug naar gesprekken",
        BizWords::CmdOpen => "Eerste gesprek openen",
        BizWords::CmdRemoveAttachment => "Eerste bijlage verwijderen",
    }
}
