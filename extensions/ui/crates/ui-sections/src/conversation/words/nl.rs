//! What the Conversation section says in Dutch.

use super::ConversationSay;

#[must_use]
pub(super) const fn text(key: ConversationSay) -> &'static str {
    match key {
        ConversationSay::WithheldHere => "{{what}} is niet beschikbaar op dit apparaat.",
        ConversationSay::CanRename => "Een gesprek hernoemen",
        ConversationSay::CanArchive => "Een gesprek archiveren",
        ConversationSay::CanDelete => "Een gesprek verwijderen",
        ConversationSay::CanStop => "Een antwoord stoppen",
        ConversationSay::CanCopy => "Een bericht kopiëren",
        ConversationSay::CanArtifacts => "Openen wat een agent heeft gemaakt",
        ConversationSay::CanMentions => "Een document of persoon vermelden",
        ConversationSay::CanAttachments => "Een bestand bijvoegen",
        ConversationSay::CanModels => "Een model kiezen",
        ConversationSay::CanEffort => "De inspanning kiezen",
        ConversationSay::CanCommands => "Slash-opdrachten",
        ConversationSay::CanQuestions => "De vraag van een agent beantwoorden",
        ConversationSay::CanReviews => "De wijzigingen van een agent beoordelen",
        ConversationSay::CanRetry => "Het antwoord opnieuw vragen",
        ConversationSay::CanEditResend => "Een verzonden bericht bewerken",
        ConversationSay::CanRevert => "Teruggaan naar een eerder bericht",
        ConversationSay::Unreachable => "De instantie is niet bereikbaar.",
        ConversationSay::Gone => "Dit gesprek bestaat niet meer.",
        ConversationSay::NoAgent => "Er is geen agent beschikbaar om mee te praten.",
    }
}
