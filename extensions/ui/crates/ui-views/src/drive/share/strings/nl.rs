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
        W::ReasonRefused => "Delen is niet beschikbaar vanuit deze sessie: {{reason}}",
        W::LinksRefused => "De link is niet gemaakt: {{reason}}",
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
        W::OutsideOffer => {
            "{{email}} hoort nog niet bij het bedrijf: nodig deze persoon uit om te bekijken, {{days}} dagen lang."
        },
        W::OutsideSend => "Uitnodigen per e-mail",
        W::InviteMade => "Uitnodiging voor {{email}}",
        W::InviteOnce => "Verstuur hem nu: de link wordt niet opnieuw getoond.",
        W::InviteMail => "Versturen per e-mail",
        W::InviteCopy => "Uitnodigingslink kopiëren",
        W::InviteSubject => "{{name}}, met je gedeeld",
        W::InviteBody => "Hallo,\n\nIk deel „{{name}}” met je:\n{{url}}\n",
        W::PersonUnavailable => {
            "Deze instantie geeft hier geen eigen sessie, dus wijzigingen gaan als de app."
        },
        W::PersonEnded => "Je eigen sessie is verlopen: meld je aan als jezelf om te delen.",
        W::PersonOn => "Aangemeld als jezelf.",
        W::PersonRenewing => "Je eigen sessie wordt vernieuwd.",
        W::History => "Toegangsgeschiedenis",
        W::RevokeAll => "Alles intrekken",
        W::OwnerWithheld => {
            "Toegangsgeschiedenis en Alles intrekken zijn nog niet beschikbaar in deze app: gebruik Governance."
        },
        W::LinksRules => {
            "Een link blijft tot 30 dagen geldig. Een wachtwoord, als je er een zet, heeft 8 tekens of meer."
        },
        W::RuleDays => "Kies een vervaldatum tussen morgen en over 30 dagen.",
        W::RulePassword => "Het wachtwoord heeft 8 tekens en hoogstens 72 bytes nodig.",
        W::CmdInviteEmail => "Het getypte e-mailadres van buiten uitnodigen",
        W::CmdMailInvite => "De uitnodiging per e-mail versturen",
        W::CmdCopyInvite => "De uitnodigingslink kopiëren",
        W::CmdHideInvite => "De nieuwe uitnodiging verbergen",
    }
}
