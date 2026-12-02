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
    }
}
