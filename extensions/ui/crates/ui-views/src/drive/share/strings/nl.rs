//! The share panel's words in Dutch.

use super::ShareWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Share => "Delen",
        W::ShareTitle => "{{name}} delen",
        W::Invite => "Uitnodigen op naam of e-mail",
        W::InviteSend => "Uitnodigen",
        W::People => "Mensen met toegang",
        W::Loading => "Toegang laden",
        W::You => "Jij",
        W::Owner => "Eigenaar",
        W::LevelView => "Bekijken",
        W::LevelComment => "Reageren",
        W::LevelEdit => "Bewerken",
        W::LevelShare => "Delen",
        W::LevelOf => "Toegang van {{name}}",
        W::Remove => "Toegang intrekken",
        W::MakeOwner => "Eigenaar maken",
        W::FromFolder => "Uit de map {{folder}}",
        W::ReasonYou => "Wat je hier wijzigt, gebeurt als jou.",
        W::ReasonSignIn => {
            "Meld je aan om als jezelf te bepalen wie toegang heeft, of wijzig het in Governance."
        },
        W::ReasonLevel => {
            "Met jouw toegang ({{level}}) kun je dit document niet delen: de eigenaar wel."
        },
        W::ReasonGovernance => {
            "Wijzig in Governance wie toegang heeft: alleen jij kunt dit document delen."
        },
        W::SignIn => "Aanmelden",
        W::Governance => "Openen in Governance",
        W::CopyLink => "Link kopiëren",
        W::Cancel => "Annuleren",
        W::LinksTitle => "Openbare link",
        W::LinksHint => "Iedereen met een link kan dit document lezen zonder aan te melden.",
        W::LinksExpiry => "Link verloopt",
        W::LinksCreate => "Link maken",
        W::LinksNew => "Nieuwe openbare link",
        W::LinksOnce => "Kopieer hem nu: hij wordt niet meer getoond.",
        W::LinksCopy => "Openbare link kopiëren",
        W::LinksHide => "Klaar",
        W::LinksNone => "Geen actieve openbare links",
        W::LinksExpires => "Verloopt op {{date}}",
        W::LinksNever => "Nog niet geopend",
        W::LinksOpens => "{{count}} keer geopend, laatst {{when}}",
        W::LinksProtected => "Wachtwoord",
        W::LinksRevoke => "Intrekken",
        W::LinksConfirm => "Link intrekken",
        W::InvitesTitle => "Uitnodigingen",
        W::InvitesNone => "Geen openstaande uitnodigingen",
        W::InvitesPending => "Openstaand",
        W::InvitesClaimed => "Geaccepteerd",
        W::InvitesExpires => "{{level}}, verloopt op {{date}}",
        W::InvitesRevoke => "Intrekken",
        W::InvitesConfirm => "Uitnodiging intrekken",
        W::TransferTitle => "{{name}} overdragen",
        W::TransferText => "{{person}} wordt de eigenaar. Jij houdt bewerktoegang.",
        W::TransferConfirm => "Overdragen aan {{person}}",
        W::CardGrantTitle => "Mag de agent delen?",
        W::CardTransferTitle => "Mag de agent het eigendom overdragen?",
        W::CardRevokeTitle => "Mag de agent toegang intrekken?",
        W::CardGrant => "{{target}} delen met {{subject}}, {{level}}",
        W::CardTransfer => {
            "{{subject}} eigenaar maken van {{target}}. De huidige eigenaar houdt bewerktoegang."
        },
        W::CardRevoke => "Ieders toegang tot {{target}} intrekken: alleen de eigenaar houdt die.",
        W::CardNote => "Notitie: {{note}}",
        W::CardAsYou => "Als je het toestaat, gebeurt het als jou.",
        W::CardApprove => "Toestaan",
        W::CardDeny => "Weigeren",
        W::CardRole => "Rol: {{level}}",
        W::CardRoleMenu => "De rol wijzigen",
        W::CardReason => "Waarom je weigert",
        W::CardReasonHint => "Zeg de agent wat hij in plaats daarvan moet doen",
        W::CardSendDeny => "Weigeren met reden",
        W::CardEnded => "Je sessie is verlopen. Meld je opnieuw aan en het gebeurt als jou.",
        W::CardSignIn => "Opnieuw aanmelden",
        W::CardMissing => "niet opgegeven",
        W::CmdOpen => "Dit document delen",
        W::CmdClose => "Delen sluiten",
        W::CmdInvite => "De genoemde mensen uitnodigen",
        W::CmdRoles => "De toegang van deze persoon wijzigen",
        W::CmdSetRole => "Deze persoon alleen laten bekijken",
        W::CmdRemove => "De toegang van deze persoon intrekken",
        W::CmdTransfer => "Deze persoon eigenaar maken",
        W::CmdConfirmTransfer => "Het eigendom overdragen",
        W::CmdCancelTransfer => "Het eigendom houden",
        W::CmdCreateLink => "Een openbare link maken",
        W::CmdCopyNewLink => "De nieuwe openbare link kopiëren",
        W::CmdHideNewLink => "De nieuwe openbare link verbergen",
        W::CmdAskRevokeLink => "Deze openbare link intrekken",
        W::CmdRevokeLink => "Het intrekken van de link bevestigen",
        W::CmdAskRevokeInvite => "Deze uitnodiging intrekken",
        W::CmdRevokeInvite => "Het intrekken van de uitnodiging bevestigen",
        W::CmdCancelRevoke => "Behouden",
        W::CmdCopyDocument => "De link van het document kopiëren",
        W::CmdSignIn => "Aanmelden om als jezelf te delen",
        W::CmdGovernance => "Delen openen in Governance",
        W::CmdCardApprove => "Het delen door de agent toestaan",
        W::CmdCardRole => "De rol wijzigen die de agent vraagt",
        W::CmdCardReason => "Het delen door de agent weigeren met een reden",
        W::CmdCardDeny => "Het delen door de agent weigeren",
        W::CmdCardCancel => "De reden wegleggen",
        W::CmdCardSignIn => "Opnieuw aanmelden om het toe te staan",
    }
}
