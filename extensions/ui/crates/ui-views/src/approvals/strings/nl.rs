//! The approvals page's words in Dutch.

use super::ApprovalWords;

#[must_use]
pub(super) const fn text(key: ApprovalWords) -> &'static str {
    match key {
        ApprovalWords::Approvals => "Goedkeuringen",
        ApprovalWords::List => "Goedkeuringsverzoeken en recente beslissingen",
        ApprovalWords::Waiting => "Wachten op jou",
        ApprovalWords::Recent => "Recente beslissingen",
        ApprovalWords::Empty => "Er wacht niets op je en er is onlangs niets beslist.",
        ApprovalWords::Unavailable => "Goedkeuringen niet beschikbaar",
        ApprovalWords::Retry => "Opnieuw",
        ApprovalWords::LapsesNow => "Verloopt nu",
        ApprovalWords::LapsesMinutes => "Verloopt over {{count}} min",
        ApprovalWords::LapsesHours => "Verloopt over {{hours}} u {{minutes}} min",
        ApprovalWords::Allowed => "Eenmalig goedgekeurd",
        ApprovalWords::AllowedForSession => "Goedgekeurd voor de sessie",
        ApprovalWords::AllowedAlways => "Altijd toegestaan",
        ApprovalWords::Denied => "Geweigerd",
        ApprovalWords::ByYou => "{{decision}} door jou",
        ApprovalWords::Elsewhere => "{{decision}} op een ander apparaat",
        ApprovalWords::TimedOut => "Verlopen",
        ApprovalWords::WaitingLabel => "{{tool}}, gevraagd door {{agent}}",
        ApprovalWords::CmdOpen => "Dit verzoek openen",
        ApprovalWords::CmdReload => "De goedkeuringen opnieuw laden",
        ApprovalWords::Allow => "Toestaan",
        ApprovalWords::AllowSession => "Toestaan voor deze sessie",
        ApprovalWords::AllowAlways => "Altijd toestaan",
        ApprovalWords::Deny => "Weigeren",
        ApprovalWords::DenyWithReason => "Weigeren met een reden",
        ApprovalWords::Reason => "Reden",
        ApprovalWords::ReasonPlaceholder => "Wat moet het in plaats daarvan doen?",
        ApprovalWords::SendDeny => "Weigering versturen",
        ApprovalWords::Cancel => "Annuleren",
        ApprovalWords::ConfirmAllow => "Toestaan bevestigen",
        ApprovalWords::WidensTitle => "Dit verruimt de sandbox",
        ApprovalWords::WidensNext => {
            "Bevestig om het toe te staan, of annuleer om het gesloten te houden."
        },
        ApprovalWords::GrantRead => "Geeft leestoegang tot {{path}}",
        ApprovalWords::GrantWrite => "Geeft schrijftoegang tot {{path}}",
        ApprovalWords::GrantNetwork => "Geeft netwerktoegang tot {{host}}:{{port}}",
        ApprovalWords::AskedBy => "Gevraagd door {{agent}}",
        ApprovalWords::HeldBy => "Vastgehouden door {{rule}}",
        ApprovalWords::AskedWhen => "Gevraagd {{when}}. {{lapses}}.",
        ApprovalWords::Request => "Verzoek",
        ApprovalWords::NotSent => "De beslissing is niet doorgekomen",
        ApprovalWords::StillWaiting => "Het verzoek wacht nog. Probeer het opnieuw.",
        ApprovalWords::Gone => "Dit verzoek wacht niet meer.",
        ApprovalWords::Sending => "Versturen",
        ApprovalWords::Loading => "Goedkeuringen laden",
        ApprovalWords::EmptyTitle => "Er wacht niets op je.",
        ApprovalWords::EmptyNext => {
            "Vastgehouden aanroepen uit je sessies verschijnen hier zodra ze binnenkomen."
        },
        ApprovalWords::Expired => "Verlopen vóór een beslissing",
        ApprovalWords::ByWho => "{{outcome}} door {{who}}",
        ApprovalWords::NotHere => "Hier niet beschikbaar",
        ApprovalWords::StaleSince => "Getoond van {{when}}. {{cause}}",
        ApprovalWords::Refresh => "Vernieuwen",
        ApprovalWords::WaitingCount => "{{count}} wachtend",
        ApprovalWords::RowSaid => "{{title}}, {{subject}}, {{meta}}",
        ApprovalWords::Decided => "{{outcome}}, {{when}}.",
    }
}
