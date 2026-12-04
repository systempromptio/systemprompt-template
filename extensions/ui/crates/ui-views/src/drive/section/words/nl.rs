//! The Drive section's pages in Dutch.

use super::DriveWords;

#[must_use]
pub(super) const fn text(key: DriveWords) -> &'static str {
    if let Some(word) = head(key) {
        return word;
    }
    if let Some(word) = middle(key) {
        return word;
    }
    tail(key)
}

const fn head(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Title | DriveWords::Top => Some("Drive"),
        DriveWords::Scopes => Some("Welke documenten"),
        DriveWords::Recent => Some("Recent"),
        DriveWords::Mine => Some("Mijn bestanden"),
        DriveWords::Shared => Some("Gedeeld"),
        DriveWords::Search => Some("Zoeken op naam"),
        DriveWords::ClearSearch => Some("Zoekopdracht wissen"),
        DriveWords::BackTo => Some("Terug naar {{folder}}"),
        DriveWords::Path => Some("Pad"),
        DriveWords::SortName | DriveWords::NameLabel => Some("Naam"),
        DriveWords::SortModified => Some("Laatst gewijzigd"),
        DriveWords::SortKind => Some("Type"),
        DriveWords::SortBy => Some("Sorteren: {{key}}"),
        DriveWords::SortTitle => Some("Sorteren op"),
        DriveWords::New => Some("Nieuw"),
        DriveWords::NewTitle => Some("Toevoegen aan deze map"),
        DriveWords::NewFolder => Some("Nieuwe map"),
        DriveWords::NewDocument => Some("Nieuw document"),
        DriveWords::NewSheet => Some("Nieuwe spreadsheet"),
        DriveWords::NewDeck => Some("Nieuwe presentatie"),
        DriveWords::Upload => Some("Een bestand uploaden"),
        DriveWords::Uploading => Some("{{name}} wordt geüpload…"),
        DriveWords::UploadFailed => Some("{{name}} is niet geüpload"),
        DriveWords::Loading => Some("Documenten laden"),
        DriveWords::EmptyFolder => {
            Some("Deze map is leeg. Voeg een map, document of bestand toe met Nieuw.")
        },
        DriveWords::EmptyRecent => {
            Some("Onlangs niets geopend. Documenten die je opent of wijzigt verschijnen hier.")
        },
        DriveWords::EmptyShared => Some("Er is nog niets met je gedeeld."),
        DriveWords::NoMatches => Some("Geen naam komt overeen met “{{query}}”."),
        DriveWords::ListFailed => Some("De documenten konden niet worden gelezen"),
        DriveWords::Offline => Some("Je bent offline"),
        DriveWords::Retry => Some("Opnieuw proberen"),
        DriveWords::More => Some("Meer tonen"),
        DriveWords::Folder => Some("Map"),
        DriveWords::KindMarkdown => Some("Markdown"),
        DriveWords::KindText => Some("Tekst"),
        DriveWords::KindWord => Some("Document"),
        DriveWords::KindSlides => Some("Presentatie"),
        DriveWords::KindSheet => Some("Spreadsheet"),
        DriveWords::KindPdf => Some("PDF"),
        DriveWords::KindImage => Some("Afbeelding"),
        DriveWords::KindOther => Some("Bestand"),
        DriveWords::OwnedBy => Some("Van {{owner}}"),
        DriveWords::Actions => Some("Acties voor {{name}}"),
        _ => None,
    }
}

const fn middle(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Open => Some("Openen"),
        DriveWords::Rename | DriveWords::RenameTitle => Some("Naam wijzigen"),
        DriveWords::Move => Some("Verplaatsen"),
        DriveWords::Copy => Some("Kopie maken"),
        DriveWords::Share => Some("Delen"),
        DriveWords::Select => Some("Selecteren"),
        DriveWords::Trash => Some("Naar prullenbak"),
        DriveWords::SelectedCount => Some("{{count}} geselecteerd"),
        DriveWords::SelectAll => Some("Alles selecteren"),
        DriveWords::Done => Some("Klaar"),
        DriveWords::Picked => Some("Geselecteerd"),
        DriveWords::Save => Some("Opslaan"),
        DriveWords::Create => Some("Maken"),
        DriveWords::Cancel => Some("Annuleren"),
        DriveWords::MoveTitle => Some("Verplaatsen naar"),
        DriveWords::CopyTitle => Some("Kopiëren naar"),
        DriveWords::MoveHere => Some("Hierheen verplaatsen"),
        DriveWords::CopyHere => Some("Hierheen kopiëren"),
        DriveWords::NoFolders => Some("Geen mappen hier."),
        DriveWords::TrashTitle => Some("Naar prullenbak verplaatsen?"),
        DriveWords::TrashOne => {
            Some("“{{name}}” verdwijnt uit de Drive. Je kunt het direct daarna terugzetten.")
        },
        DriveWords::TrashFolder => {
            Some("De map “{{name}}” wordt verwijderd. Dit kan niet ongedaan worden gemaakt.")
        },
        DriveWords::TrashMany => Some(
            "{{count}} items verdwijnen uit de Drive. Mappen daartussen worden definitief verwijderd.",
        ),
        DriveWords::Trashed => Some("“{{name}}” naar prullenbak verplaatst."),
        DriveWords::Undo => Some("Ongedaan maken"),
        DriveWords::Dismiss => Some("Sluiten"),
        DriveWords::Comments => Some("Opmerkingen"),
        DriveWords::CommentsCount => Some("Opmerkingen ({{count}})"),
        DriveWords::NoComments => Some("Nog geen opmerkingen. Schrijf hieronder de eerste."),
        DriveWords::AddComment => Some("Opmerking toevoegen"),
        DriveWords::Post => Some("Plaatsen"),
        DriveWords::Resolve => Some("Oplossen"),
        DriveWords::Reopen => Some("Heropenen"),
        DriveWords::Resolved => Some("Opgelost"),
        DriveWords::Revisions => Some("Revisies"),
        DriveWords::NoRevisions => Some("Nog geen revisies."),
        DriveWords::ByAgent => Some("{{name}} (agent)"),
        DriveWords::Restore => Some("Herstellen"),
        DriveWords::RestoreTitle => Some("Deze revisie herstellen?"),
        _ => None,
    }
}

const fn tail(key: DriveWords) -> &'static str {
    match key {
        DriveWords::RestoreBody => {
            "Het document gaat terug naar deze revisie als een nieuwe. Er gaat niets verloren."
        },
        DriveWords::Earlier => "Je leest een eerdere revisie.",
        DriveWords::Latest => "Terug naar de nieuwste",
        DriveWords::Proposed => "Het herstel wacht op beoordeling voordat het wordt doorgevoerd.",
        DriveWords::DocLoading => "Document laden",
        DriveWords::NoPreview => "Dit soort bestand heeft hier geen voorbeeld.",
        DriveWords::EmptyDoc => "Dit document is leeg.",
        DriveWords::DocFailed => "Het document kon niet worden getoond",
        DriveWords::PageOf => "Paginaweergave van {{name}}",
        DriveWords::ShareTitle => "“{{name}}” delen",
        DriveWords::FindPeople => "Mensen toevoegen op naam of e-mail",
        DriveWords::Find => "Zoeken",
        DriveWords::Level => "Toegang voor nieuwe mensen",
        DriveWords::CanView => "Kan bekijken",
        DriveWords::CanComment => "Kan reageren",
        DriveWords::CanEdit => "Kan bewerken",
        DriveWords::CanShare => "Kan delen",
        DriveWords::Owner => "Eigenaar",
        DriveWords::Add => "Toevoegen",
        DriveWords::Invite => "{{email}} uitnodigen",
        DriveWords::NobodyFound => {
            "Niemand komt overeen. Typ een volledig e-mailadres om uit te nodigen."
        },
        DriveWords::People => "Mensen met toegang",
        DriveWords::OnlyOwner => "Alleen {{owner}} heeft toegang.",
        DriveWords::Inherited => "Van de map {{folder}}",
        DriveWords::Remove => "Verwijderen",
        DriveWords::Invites => "Uitnodigingen",
        DriveWords::InviteWaiting => "Nog niet geaccepteerd",
        DriveWords::InviteClaimed => "Geaccepteerd",
        DriveWords::Links => "Openbare links",
        DriveWords::NoLinks => "Geen openbare link. Iedereen met een link kan het document lezen.",
        DriveWords::CreateLink => "Openbare link maken",
        DriveWords::LinkMade => "Link gemaakt. Kopieer hem nu: hij wordt maar één keer getoond.",
        DriveWords::CopyLink => "Link kopiëren",
        DriveWords::LinkOpened => "{{count}} keer geopend",
        DriveWords::LinkExpires => "Tot {{date}}",
        DriveWords::Revoke => "Intrekken",
        DriveWords::ShareLoading => "Lezen wie toegang heeft",
        // Why: every key is answered above; the other two tables own the rest.
        _ => "",
    }
}
