//! What a reply's error says in Dutch.

use super::ErrorWords;

#[must_use]
pub(super) const fn text(key: ErrorWords) -> &'static str {
    match key {
        ErrorWords::Details => "Details",
        ErrorWords::HideDetails => "Details verbergen",
        ErrorWords::PolicyTitle => "Geblokkeerd door beleid",
        ErrorWords::NextPolicy => {
            "Vraag een beheerder het beleid te wijzigen, of probeer het anders."
        },
        ErrorWords::UnreachableTitle => "Governance onbereikbaar",
        ErrorWords::NextUnreachable => {
            "De beleidsdienst antwoordde niet, dus er is niets verstuurd. Dit lag niet aan jou: probeer het zo opnieuw."
        },
        ErrorWords::NextGovernanceRefused => {
            "Een governanceregel weigerde dit verzoek. Vraag een beheerder het beleid te wijzigen, of probeer het anders."
        },
        ErrorWords::RuleRefused => {
            "De regel {{rule}} weigerde dit verzoek. Vraag een beheerder het beleid te wijzigen, of probeer het anders."
        },
        ErrorWords::NotSent => "Bericht niet verstuurd",
        ErrorWords::NextSend => {
            "Je bericht blijft hier bewaard. Stuur het opnieuw wanneer je klaar bent."
        },
        ErrorWords::SecretFound => "De geheimenscan vond: {{what}}.",
        ErrorWords::SecretFoundIn => "De geheimenscan vond: {{what}}, in {{place}}.",
        ErrorWords::AbortedTitle => "Antwoord gestopt",
        ErrorWords::AbortedNext => "Stuur een bericht om verder te gaan.",
        ErrorWords::AuthTitle => "Aanmelding verlopen",
        ErrorWords::AuthNext => "Meld je opnieuw aan en probeer het nog eens.",
        ErrorWords::LengthTitle => "Antwoord afgebroken",
        ErrorWords::LengthNext => "Vraag de assistent om verder te gaan.",
        ErrorWords::OverflowTitle => "Gesprek te lang",
        ErrorWords::OverflowNext => "Start een nieuwe sessie, of comprimeer deze.",
        ErrorWords::FilterTitle => "Antwoord tegengehouden door de provider",
        ErrorWords::FilterNext => "Formuleer het verzoek anders.",
        ErrorWords::ApiTitle => "Provider niet beschikbaar",
        ErrorWords::ApiNext => "Probeer het zo opnieuw.",
        ErrorWords::UnknownTitle => "Antwoord onderbroken",
        ErrorWords::UnknownNext => "Probeer het laatste bericht opnieuw.",
    }
}
