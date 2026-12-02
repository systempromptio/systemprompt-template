//! The Library's words in Dutch.

use super::LibraryWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: LibraryWords) -> &'static str {
    match key {
        LibraryWords::Title => "Drive",
        LibraryWords::ScopeLabel => "Tonen",
        LibraryWords::Recent => "Recent",
        LibraryWords::Mine => "Van mij",
        LibraryWords::Shared => "Met mij gedeeld",
        LibraryWords::Chats => "Uit deze chat",
        LibraryWords::Search => "Zoeken op naam",
        LibraryWords::Upload => "Uploaden",
        LibraryWords::Uploading => "“{{name}}” uploaden…",
        LibraryWords::Refresh => "Vernieuwen",
        LibraryWords::Loading => "De Drive laden",
        LibraryWords::Empty => "Geen documenten hier.",
        LibraryWords::NoMatches => "Geen documentnaam komt overeen met “{{query}}”.",
        LibraryWords::ListFailed => "De Drive kon niet worden gelezen.",
        LibraryWords::Retry => "Opnieuw proberen",
        LibraryWords::More => "Meer documenten laden",
        LibraryWords::FolderKind => "Map",
        LibraryWords::Updated => "Bijgewerkt op {{date}}",
        LibraryWords::FolderUp => "Terug naar {{folder}}",
        LibraryWords::PaneLabel => "Documentweergave",
        LibraryWords::PaneRead => "Document",
        LibraryWords::PaneComments => "Opmerkingen",
        LibraryWords::PaneShare => "Delen",
        LibraryWords::Opening => "Het document openen",
        LibraryWords::Unreadable => "Dit document kan niet op de telefoon worden getoond.",
        LibraryWords::BodyFailed => "Het document kon niet worden geopend.",
        LibraryWords::Previous => "Vorige pagina",
        LibraryWords::Next => "Volgende pagina",
        LibraryWords::PageOf => "{{page}} / {{count}}",
        LibraryWords::PageLoading => "Pagina {{page}} tekenen",
        LibraryWords::CommentsLoading => "De opmerkingen lezen",
        LibraryWords::NoComments => "Nog geen opmerkingen.",
        LibraryWords::CommentsFailed => "De opmerkingen konden niet worden gelezen.",
        LibraryWords::Resolved => "Opgelost",
        LibraryWords::Reply => "Beantwoorden",
        LibraryWords::ReplyTo => "Antwoord aan {{author}}",
        LibraryWords::CancelReply => "Annuleren",
        LibraryWords::CommentField => "Opmerking toevoegen",
        LibraryWords::Send => "Verzenden",
        LibraryWords::ReadOnly => {
            "Je kunt dit document en zijn opmerkingen lezen, maar niet schrijven."
        },
        LibraryWords::PdfNoComments => "Een pdf neemt geen opmerkingen.",
        LibraryWords::Someone => "Iemand",
        LibraryWords::Wrote => "{{author}} schreef: {{body}}",
        LibraryWords::ShareHint => "Wie dit document kan zien",
        LibraryWords::ShareLoading => "Lezen wie toegang heeft",
        LibraryWords::ShareFailed => "Kon niet lezen wie toegang heeft.",
        LibraryWords::Owner => "Eigenaar",
        LibraryWords::YourAccess => "Jouw toegang",
        LibraryWords::Inherited => "Vanuit {{folder}}",
        LibraryWords::LevelOwn => "Eigenaar",
        LibraryWords::LevelEdit => "Bewerken",
        LibraryWords::LevelComment => "Reageren",
        LibraryWords::LevelView => "Bekijken",
        LibraryWords::LevelShare => "Delen",
        LibraryWords::CopyLink => "Interne link kopiëren",
        LibraryWords::LinkCopied => "Interne link gekopieerd",
        LibraryWords::LinkCopiedHint => "Alleen mensen met toegang kunnen hem openen",
        LibraryWords::PictureOf => "Afbeelding van {{name}}",
        LibraryWords::NotOffered => "Nog niet op de telefoon",
    }
}
