//! The open document's words in Dutch.

use super::WorkspaceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: WorkspaceWords) -> &'static str {
    match key {
        WorkspaceWords::Workspace => "Geopend document",
        WorkspaceWords::Bar => "Documenthulpmiddelen",
        WorkspaceWords::Outline => "Inhoud",
        WorkspaceWords::ShowOutline => "Inhoud tonen",
        WorkspaceWords::HideOutline => "Inhoud verbergen",
        WorkspaceWords::ShowMarks => "Opmerkingen in het document tonen",
        WorkspaceWords::Present => "Presenteren",
        WorkspaceWords::ExitPresent => "Presentatie verlaten",
        WorkspaceWords::Share => "Delen",
        WorkspaceWords::ShareLevel => {
            "Met je toegang kun je dit document niet delen: de eigenaar wel."
        },
        WorkspaceWords::Download => "Downloaden",
        WorkspaceWords::Mode => "Modus",
        WorkspaceWords::ModeRead => "Lezen",
        WorkspaceWords::ModeEdit => "Bewerken",
        WorkspaceWords::EditLater => {
            "Bewerken komt in een latere versie. Lees en reageer hier, of open het document in de browser."
        },
        WorkspaceWords::EditLevel => {
            "Met je toegang kun je dit document lezen: de eigenaar kan je het laten bewerken."
        },
        WorkspaceWords::CmdEdit => "Het document bewerken",
        WorkspaceWords::CmdRead => "Het document lezen",
        WorkspaceWords::HereNow => "Nu hier: {{names}}",
        WorkspaceWords::MoreHere => "+{{count}}",
        WorkspaceWords::Loading => "Het document laden",
        WorkspaceWords::NextOpen => "Open het in plaats daarvan in de browser.",
        WorkspaceWords::ImageLoading => "De afbeelding tekenen",
        WorkspaceWords::PdfPrevious => "Vorige pagina",
        WorkspaceWords::PdfNext => "Volgende pagina",
        WorkspaceWords::PdfPage => "{{page}} / {{count}}",
        WorkspaceWords::PdfPageLoading => "De pagina tekenen",
        WorkspaceWords::Unknown => {
            "Dit soort bestand wordt hier niet getoond. Download het om het te openen."
        },
        WorkspaceWords::Unviewable => {
            "Dit apparaat kan dit bestand hier niet tonen. Download het om het te openen."
        },
        WorkspaceWords::Empty => "Dit document is leeg.",
        WorkspaceWords::MarksHere => "Opmerkingen hier: {{count}}",
        WorkspaceWords::Details => "Details",
        WorkspaceWords::History => "Geschiedenis",
        WorkspaceWords::NoHistory => "Nog geen revisies vastgelegd.",
        WorkspaceWords::Comments => "Opmerkingen",
        WorkspaceWords::CommentsLoading => "De opmerkingen laden",
        WorkspaceWords::NextComments => "Open het tabblad opnieuw om het nog eens te proberen.",
        WorkspaceWords::Filter => "Welke opmerkingen",
        WorkspaceWords::FilterOpen => "Open ({{count}})",
        WorkspaceWords::FilterResolved => "Opgelost ({{count}})",
        WorkspaceWords::NoOpen => {
            "Geen open opmerkingen. Selecteer tekst in het document, of druk op Nieuwe opmerking."
        },
        WorkspaceWords::NoResolved => "Geen opgeloste opmerkingen.",
        WorkspaceWords::NewComment => "Nieuwe opmerking",
        WorkspaceWords::SendComment => "Versturen",
        WorkspaceWords::OutlineCurrent => "{{heading}} (u bent hier)",
        WorkspaceWords::ReadOnly => "Je kunt dit document en de opmerkingen lezen, niet schrijven.",
        WorkspaceWords::PdfNoComments => "Een pdf neemt geen opmerkingen aan.",
        WorkspaceWords::AnchorOn => "Over ‘{{quote}}’",
        WorkspaceWords::CommentGone => "Deze opmerking staat niet meer in het document.",
        WorkspaceWords::Reply => "Reageren",
        WorkspaceWords::ReplyField => "Reageer, of noem @Agent",
        WorkspaceWords::SendReply => "Versturen",
        WorkspaceWords::CancelReply => "Annuleren",
        WorkspaceWords::Resolve => "Oplossen",
        WorkspaceWords::Reopen => "Heropenen",
        WorkspaceWords::Resolved => "Opgelost",
        WorkspaceWords::NextThread => "Probeer het opnieuw, of open het document in de browser.",
        WorkspaceWords::CmdBack => "Terug naar de Drive",
        WorkspaceWords::CmdOutline => "Inhoud tonen of verbergen",
        WorkspaceWords::CmdMarks => "Opmerkingen in het document tonen of verbergen",
        WorkspaceWords::CmdDrawer => "Zijpaneel tonen of verbergen",
        WorkspaceWords::CmdHeading => "Naar deze kop gaan",
        WorkspaceWords::CmdPresent => "Het document schermvullend presenteren",
        WorkspaceWords::CmdExitPresent => "De presentatie verlaten",
        WorkspaceWords::CmdShare => "Dit document delen",
        WorkspaceWords::CmdDownload => "Dit document downloaden",
        WorkspaceWords::CmdNameMenu => "Het naammenu van het document tonen of verbergen",
        WorkspaceWords::CmdOpenInfo => "De details van dit document tonen",
        WorkspaceWords::CmdOpenComments => "De opmerkingen bij dit document tonen",
        WorkspaceWords::CmdOpenVersions => "De geschiedenis van dit document tonen",
        WorkspaceWords::CmdOpenProposals => "De wijzigingen die op dit document wachten tonen",
        WorkspaceWords::CmdOpenChats => "De chats gekoppeld aan dit document tonen",
        WorkspaceWords::CmdPrevious => "Naar de vorige pagina",
        WorkspaceWords::CmdNext => "Naar de volgende pagina",
        WorkspaceWords::CmdNewComment => "Een opmerking bij het document plaatsen",
        WorkspaceWords::CmdSendComment => "De opmerking versturen",
        WorkspaceWords::CmdOpenThread => "Deze opmerking tonen",
        WorkspaceWords::CmdReplyTo => "Op deze opmerking reageren",
        WorkspaceWords::CmdSendReply => "De reactie versturen",
        WorkspaceWords::CmdCancelReply => "De reactie weggooien",
        WorkspaceWords::CmdResolve => "Deze opmerking oplossen",
        WorkspaceWords::CmdRestore => "Deze versie terugzetten",
        WorkspaceWords::CmdReopen => "Deze opmerking heropenen",
        WorkspaceWords::CmdShowOpen => "Open opmerkingen tonen",
        WorkspaceWords::CmdShowResolved => "Opgeloste opmerkingen tonen",
        WorkspaceWords::PaneMore => "Meer acties",
        WorkspaceWords::PaneInfo => "Details, opmerkingen en geschiedenis",
        WorkspaceWords::OpenInDrive => "Openen in de Drive",
        WorkspaceWords::CmdOpenInDrive => "Het document openen op de Drive-pagina",
        WorkspaceWords::CmdMore => "Meer documentacties tonen",
        WorkspaceWords::CmdCloseMore => "De overige documentacties sluiten",
        WorkspaceWords::Saved => "Opgeslagen",
        WorkspaceWords::Saving => "Opslaan",
        WorkspaceWords::Unsaved => "Nog niet opgeslagen",
        WorkspaceWords::Offline => "Offline: {{count}} wachtend",
        WorkspaceWords::AccessChanged => "Je toegang is gewijzigd",
        WorkspaceWords::Proposals => "Voorstellen",
        WorkspaceWords::NoProposals => "Er wachten geen wijzigingen op dit document.",
        WorkspaceWords::Panels => "Documentpanelen",
        WorkspaceWords::Sharing => "Delen",
        WorkspaceWords::NoSharing => "Delen staat niet open voor dit document.",
        WorkspaceWords::Rename => "Naam wijzigen",
        WorkspaceWords::Move => "Verplaatsen",
        WorkspaceWords::Restore => "Herstellen",
        WorkspaceWords::RestoreRevision => "De revisie {{label}} herstellen",
        WorkspaceWords::CmdRename => "De naam van dit document wijzigen",
        WorkspaceWords::CmdMove => "Dit document naar een andere map verplaatsen",
    }
}
