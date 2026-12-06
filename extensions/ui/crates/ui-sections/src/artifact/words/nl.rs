//! What the Artifacts section says in Dutch.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Uitvouwen",
        ArtifactSay::Collapse => "Invouwen",
        ArtifactSay::OpenInPane => "Openen in het paneel",
        ArtifactSay::Copy => "Tabel kopiëren",
        ArtifactSay::Copied => "Gekopieerd",
        ArtifactSay::Filter => "Rijen filteren",
        ArtifactSay::ClearFilter => "Filter wissen",
        ArtifactSay::NoMatch => "Geen rijen komen overeen met het filter.",
        ArtifactSay::SortedAsc => "Oplopend gesorteerd",
        ArtifactSay::SortedDesc => "Aflopend gesorteerd",
        ArtifactSay::Submit => "Versturen",
        ArtifactSay::Sending => "Bezig met versturen",
        ArtifactSay::Sent => "Verstuurd",
        ArtifactSay::NotSent => "Niet verstuurd. Probeer het opnieuw.",
        ArtifactSay::Stale => {
            "Dit formulier heeft een nieuwere versie. Controleer het en verstuur het opnieuw."
        },
        ArtifactSay::Withheld => "Nog niet beschikbaar op dit apparaat.",
        ArtifactSay::Unreadable => "Het artefact kon niet worden gelezen.",
        ArtifactSay::Retry => "Opnieuw proberen",
        ArtifactSay::Required => "Verplicht",
        ArtifactSay::KindText => "Tekst",
        ArtifactSay::KindTable => "Tabel",
        ArtifactSay::KindList => "Lijst",
        ArtifactSay::KindChart => "Grafiek",
        ArtifactSay::KindForm => "Formulier",
        ArtifactSay::Version => "Versie {{n}}",
        ArtifactSay::Count => "{{n}} artefacten",
        ArtifactSay::CountOne => "1 artefact",
        ArtifactSay::ListTitle => "Artefacten in deze chat",
        ArtifactSay::Empty => "Nog geen artefacten in deze chat.",
        ArtifactSay::Loading => "Laden",
        ArtifactSay::Edit => "Bewerken",
        ArtifactSay::Save => "Opslaan",
        ArtifactSay::Cancel => "Annuleren",
        ArtifactSay::Saving => "Bezig met opslaan",
        ArtifactSay::Saved => "Opgeslagen",
        ArtifactSay::AddItem => "Item toevoegen",
        ArtifactSay::AddRow => "Rij toevoegen",
        ArtifactSay::RemoveItem => "Item verwijderen",
        ArtifactSay::RemoveRow => "Rij verwijderen",
        ArtifactSay::EditRow => "Rij bewerken",
        ArtifactSay::Tick => "Afvinken",
        ArtifactSay::Untick => "Vinkje weghalen",
        ArtifactSay::Versions => "Versie {{n}} · {{held}} bewaard",
        ArtifactSay::VersionsTitle => "Versies",
        ArtifactSay::Preview => "Voorbeeld",
        other => more(other),
    }
}

const fn more(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Restore => "Herstellen",
        ArtifactSay::BackToLatest => "Terug naar de nieuwste",
        ArtifactSay::ShowingVersion => "Versie {{n}} wordt getoond",
        ArtifactSay::NotHeld => "Niet bewaard op dit apparaat",
        ArtifactSay::Current => "Huidig",
        ArtifactSay::KeptContext => "Bewaarde artefacten",
        ArtifactSay::KindMetrics => "Statistieken",
        ArtifactSay::KindDashboard => "Dashboard",
        ArtifactSay::KindImage => "Afbeelding",
        ArtifactSay::StaleEdit => "Elders gewijzigd; je bewerking is teruggezet. Nu versie {{n}}.",
        ArtifactSay::Unwritable => "Je bewerking kon niet worden opgeslagen; ze is teruggezet.",
        ArtifactSay::Invalid => "Die bewerking past niet bij dit artefact.",
        ArtifactSay::Untold => "Opgeslagen, maar de agent is niet ingelicht.",
        ArtifactSay::Dismiss => "Sluiten",
        ArtifactSay::NestedBlock => "Een dashboard in een dashboard wordt niet getekend.",
        ArtifactSay::TellHead => "Ik heb „{{title}}” bewerkt (versie {{n}})",
        ArtifactSay::TellTicked => "„{{title}}” afgevinkt",
        ArtifactSay::TellUnticked => "vinkje bij „{{title}}” weggehaald",
        ArtifactSay::TellRenamed => "„{{from}}” hernoemd naar „{{to}}”",
        ArtifactSay::TellAdded => "„{{title}}” toegevoegd",
        ArtifactSay::TellRemoved => "„{{title}}” verwijderd",
        ArtifactSay::TellCell => "{{column}} van {{row}} op „{{value}}” gezet",
        ArtifactSay::TellRowAdded => "een rij toegevoegd",
        ArtifactSay::TellRowRemoved => "de rij {{row}} verwijderd",
        ArtifactSay::TellText => "de tekst herschreven",
        ArtifactSay::TellRestored => "versie {{n}} hersteld",
        ArtifactSay::TellMore => "en nog {{n}}",
        ArtifactSay::Keep => "Bewaren",
        ArtifactSay::Keeping => "Bewaren…",
        ArtifactSay::KeptWord => "Bewaard",
        ArtifactSay::KeepFailed => "Niet bewaard. Probeer opnieuw.",
        ArtifactSay::UpdateKept => "Bewaarde kopie bijwerken",
        ArtifactSay::Pin => "Vastzetten",
        ArtifactSay::Unpin => "Losmaken",
        ArtifactSay::OpenInDrive => "Openen in Drive",
        ArtifactSay::Refresh => "Vernieuwen",
        ArtifactSay::DeclareLine => {
            "Dit artefact {{tools}} op {{server}} laten gebruiken namens jou?"
        },
        ArtifactSay::DeclareAllow | ArtifactSay::ConnectorAllow => "Toestaan",
        ArtifactSay::DeclareNotNow => "Niet nu",
        ArtifactSay::Declaring => "Toestaan…",
        ArtifactSay::ConnectorLine => "{{server}} toestaan voor dit artefact?",
        ArtifactSay::ConnectorDeny => "Weigeren",
        ArtifactSay::ConnectorDenied => "De connector is niet toegestaan voor dit artefact.",
        ArtifactSay::BoundNoEdit => "Live gegevens: vernieuwen zou je bewerking vervangen.",
        ArtifactSay::MissingFields => "{{n}} velden niet gevonden",
        other => rest(other),
    }
}

const fn rest(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::LiveReauth => "Je aanmelding is verlopen.",
        ArtifactSay::LiveReauthNext => "Meld je opnieuw aan en druk op Vernieuwen.",
        ArtifactSay::LiveNeedsReauth => "De connector vraagt je opnieuw aan te melden.",
        ArtifactSay::LiveNeedsReauthNext => {
            "Meld je opnieuw aan bij de connector en druk op Vernieuwen."
        },
        ArtifactSay::LiveNotConnected => "De connector is niet verbonden.",
        ArtifactSay::LiveNotConnectedNext => {
            "Verbind {{server}} in Instellingen en druk op Vernieuwen."
        },
        ArtifactSay::LiveBlocked => "Geblokkeerd door beleid.",
        ArtifactSay::LiveBlockedNext => {
            "Het beleid van deze instantie houdt artefacten weg van dit hulpmiddel. Vraag een beheerder."
        },
        ArtifactSay::LiveApproval => "Die goedkeuring is al gebruikt of verlopen.",
        ArtifactSay::LiveApprovalNext => {
            "Vraag opnieuw: druk op Vernieuwen of voer de actie nog eens uit."
        },
        ArtifactSay::LiveToolError => "Het hulpmiddel antwoordde met een fout.",
        ArtifactSay::LiveToolErrorNext => {
            "Het hulpmiddel antwoordde met een fout. Vraag de agent de koppeling na te kijken."
        },
        ArtifactSay::LiveUnavailable => "De connector is niet beschikbaar.",
        ArtifactSay::LiveUnavailableNext => {
            "De connector is nu niet beschikbaar. Probeer het later opnieuw."
        },
        ArtifactSay::LiveNotDeclared => "Dit artefact mag het hulpmiddel niet gebruiken.",
        ArtifactSay::LiveNotDeclaredNext => {
            "Sta het toe op de regel hierboven en druk op Vernieuwen."
        },
        ArtifactSay::LiveNotWriter => {
            "Alleen iemand die dit document kan bewerken kan dit toestaan."
        },
        ArtifactSay::LiveNotWriterNext => {
            "Vraag de eigenaar van het document het te openen en toe te staan."
        },
        ArtifactSay::LiveConflict => "Het document is elders gewijzigd.",
        ArtifactSay::LiveConflictNext => "Open de chat opnieuw en probeer het nog eens.",
        ArtifactSay::LiveTooLarge => "Het antwoord was te groot.",
        ArtifactSay::LiveTooLargeNext => "Vraag de agent de koppeling te beperken.",
        ArtifactSay::LiveInvalid => "Het verzoek werd niet geaccepteerd.",
        ArtifactSay::LiveInvalidNext => "Vraag de agent de koppeling na te kijken.",
        ArtifactSay::LiveOffline => "Geen verbinding met de instantie.",
        ArtifactSay::LiveOfflineNext => "Controleer je verbinding en druk op Vernieuwen.",
        ArtifactSay::LiveFailed => "Dat is niet gelukt.",
        ArtifactSay::LiveFailedNext => "Probeer het later opnieuw.",
        ArtifactSay::LiveWithheld => "Live gegevens zijn nog niet beschikbaar op dit apparaat.",
        ArtifactSay::LiveWithheldNext => "Open dit artefact op de desktop.",
        ArtifactSay::LiveNotInManifest => {
            "Dit hulpmiddel hoort niet bij wat het artefact mag gebruiken."
        },
        ArtifactSay::LiveNotInManifestNext => {
            "Vraag de agent het voor te stellen en sta het hier toe."
        },
        ArtifactSay::LiveNoContext => "Dit gesprek kon niet op de instantie worden vastgelegd.",
        ArtifactSay::LiveNoContextNext => "Meld je opnieuw aan en probeer het nog eens.",
        ArtifactSay::ActionRunning => "Bezig",
        ArtifactSay::ActionChanged => {
            "Deze actie is veranderd sinds de vraag. Er is niets verzonden; kies Niet toestaan en vraag opnieuw."
        },
        ArtifactSay::KeptCount => "{{n}} bewaard",
        ArtifactSay::More => "Meer",
        _ => "",
    }
}
