//! What the Governance cards say in Dutch.

use super::CardWords;

#[must_use]
pub(super) const fn text(key: CardWords) -> &'static str {
    match key {
        CardWords::Filter => "Tonen",
        CardWords::FilterAll => "Alle beslissingen",
        CardWords::FilterAllowed => "Toegestaan",
        CardWords::FilterDenied => "Geweigerd",
        CardWords::FilterTitle => "Beslissingen tonen",
        CardWords::Today => "Vandaag",
        CardWords::Yesterday => "Gisteren",
        CardWords::Earlier => "Eerder",
        CardWords::Allowed => "Toegestaan",
        CardWords::Warned => "Gewaarschuwd",
        CardWords::Asked => "Gevraagd",
        CardWords::Denied => "Geweigerd",
        CardWords::Pending => "Wacht",
        CardWords::Loading => "Beslissingen laden",
        CardWords::EmptyTitle => "Nog geen beslissingen.",
        CardWords::EmptyNext => {
            "Elke toolaanroep van je agents staat hier met wat de instantie besliste."
        },
        CardWords::NoMatch => "Geen beslissingen komen overeen.",
        CardWords::Unavailable => "Governance niet beschikbaar",
        CardWords::NotHere => "Hier niet beschikbaar",
        CardWords::Retry => "Opnieuw proberen",
        CardWords::Refresh => "Vernieuwen",
        CardWords::More => "Oudere beslissingen tonen",
        CardWords::StaleSince => "Getoond vanaf {{when}}. {{cause}}",
        CardWords::NotDone => "Dat is niet gelukt. {{cause}}",
        CardWords::FactOutcome => "Uitkomst",
        CardWords::FactTool => "Tool",
        CardWords::FactSubject => "Toegepast op",
        CardWords::FactPolicy => "Beleid",
        CardWords::FactReason => "Reden",
        CardWords::FactSource => "Ingesteld door",
        CardWords::FactWhen => "Wanneer",
        CardWords::FactSession => "Sessie",
        CardWords::FactTrace => "Trace",
        CardWords::Gone => "Deze beslissing staat niet meer in de lijst.",
        CardWords::RowSaid => "{{outcome}}: {{call}}, {{when}}",
        CardWords::Decisions => "Beslissingen",
    }
}
