//! The instances views' words in Dutch.

use super::AccountsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: AccountsWords) -> &'static str {
    match key {
        AccountsWords::ActionFailed => "Dat is niet gelukt. {{cause}}",
        AccountsWords::Active => "Actief",
        AccountsWords::Add | AccountsWords::CmdAdd => "Instantie toevoegen",
        AccountsWords::AddTitle => "Een instantie toevoegen",
        AccountsWords::AddBody => {
            "Typ het adres van de instantie. Na het inloggen staat ze in je lijst; jij kiest wanneer ze actief wordt."
        },
        AccountsWords::Cancel => "Annuleren",
        AccountsWords::Connect | AccountsWords::PillSignIn | AccountsWords::SignIn => "Inloggen",
        AccountsWords::Description => {
            "Je skills, agents, servers en regels komen van de actieve instantie. Log in op zoveel instanties als je nodig hebt; er is er steeds één actief."
        },
        AccountsWords::Dismiss => "Sluiten",
        AccountsWords::Empty => "Nog geen instanties. Voeg er een toe om te beginnen.",
        AccountsWords::ExpiryTitle => "Je sessie loopt binnenkort af",
        AccountsWords::ExpiryBody => {
            "Chats en de Drive kunnen namens jou handelen tot {{time}}. Vernieuw nu zodat ze niet stoppen."
        },
        AccountsWords::LapseExpired => "Je aanmelding is verlopen",
        AccountsWords::LapseRevoked => "De instantie accepteert deze aanmelding niet meer",
        AccountsWords::LapseRefused => "De instantie heeft de aanmelding geweigerd",
        AccountsWords::LapseSessionEnded => "Je sessie is verlopen",
        AccountsWords::List | AccountsWords::PillMenu | AccountsWords::Title => "Instanties",
        AccountsWords::MakeActive => "Actief maken",
        AccountsWords::Manage => "Instanties beheren",
        AccountsWords::NotNow => "Niet nu",
        AccountsWords::NoticeRegion => "Aanmelding nodig",
        AccountsWords::NoticeExpired => "Je aanmelding bij {{label}} is verlopen.",
        AccountsWords::NoticeRevoked => {
            "{{label}} accepteert de aanmelding van deze computer niet meer."
        },
        AccountsWords::NoticeRefused => "{{label}} heeft je aanmelding geweigerd.",
        AccountsWords::NoticeSessionEnded => "Je sessie op {{label}} is verlopen.",
        AccountsWords::NoticeBody => {
            "Skills, agents, modellen en de Drive van {{label}} staan stil tot je opnieuw inlogt in je browser."
        },
        AccountsWords::NoticeSessionBody => {
            "Chats en de Drive op {{label}} wachten tot je opnieuw inlogt in je browser. Geplande taken lopen door."
        },
        AccountsWords::Offline => "Je bent offline: wat elke instantie toont, kan verouderd zijn.",
        AccountsWords::OutcomeDenied => "De aanmelding is in de browser geweigerd.",
        AccountsWords::OutcomeTimedOut => {
            "De aanmelding in de browser duurde te lang. Probeer het opnieuw."
        },
        AccountsWords::OutcomeUnreachable => {
            "De instantie is niet bereikbaar. Probeer het opnieuw zodra je online bent."
        },
        AccountsWords::OutcomeFailed => "De aanmelding is niet voltooid. Probeer het opnieuw.",
        AccountsWords::PillChecking => "Verbinden",
        AccountsWords::PillConnected => "Verbonden",
        AccountsWords::PillExpiring => "Sessie loopt bijna af",
        AccountsWords::PillLabel => "Instantie {{label}}: {{status}}",
        AccountsWords::PillNone => "Geen instantie",
        AccountsWords::PillSignedOut | AccountsWords::StatusSignedOut => "Afgemeld",
        AccountsWords::PillTooOld => "Update nodig",
        AccountsWords::PillUnreachable => "Onbereikbaar",
        AccountsWords::ProbeChecking => "De instantie wordt gecontroleerd…",
        AccountsWords::ProbeConnecting | AccountsWords::Waiting => {
            "Rond het inloggen af in je browser."
        },
        AccountsWords::ProbeFound => "{{host}} gevonden. Log in om haar toe te voegen.",
        AccountsWords::ProbeRefused => "De instantie heeft dit apparaat geweigerd.",
        AccountsWords::ProbeUnreachable => {
            "Dit adres is niet bereikbaar. Controleer het adres en je verbinding."
        },
        AccountsWords::Recheck | AccountsWords::Retry => "Opnieuw proberen",
        AccountsWords::Remove => "Verwijderen",
        AccountsWords::RemoveTitle => "{{label}} verwijderen?",
        AccountsWords::RemoveBody => {
            "Dit apparaat vergeet de instantie en de aanmelding. Je kunt haar later opnieuw toevoegen."
        },
        AccountsWords::Rename => "Naam wijzigen",
        AccountsWords::RenameEmpty => "Geef de instantie een naam.",
        AccountsWords::RenameField => "Naam van de instantie",
        AccountsWords::RenameTaken => "Een andere instantie heeft die naam al.",
        AccountsWords::Renew => "Nu vernieuwen",
        AccountsWords::RowMenu => "Meer voor {{label}}",
        AccountsWords::MoveUp => "Omhoog",
        AccountsWords::MoveDown => "Omlaag",
        AccountsWords::RowMeta => "{{host}} · {{status}}",
        AccountsWords::Save => "Opslaan",
        AccountsWords::SignInAgain => "Opnieuw inloggen",
        AccountsWords::StatusChecking => "Controleren…",
        AccountsWords::StatusPersonExpired => "Je sessie is verlopen. Geplande taken lopen door.",
        AccountsWords::StatusSignedIn => "Ingelogd",
        AccountsWords::StatusSignedInAs => "Ingelogd als {{user}}",
        AccountsWords::StatusTooOld => {
            "Versie {{version}} is te oud: deze app heeft {{needs}} of nieuwer nodig"
        },
        AccountsWords::StatusUnreachable => "De instantie is niet bereikbaar",
        AccountsWords::SwitchInstance => "Andere instantie",
        AccountsWords::SwitchTo => "Overschakelen naar {{label}}",
        AccountsWords::Unavailable => "Instanties zijn nu niet beschikbaar",
        AccountsWords::UrlField => "Adres van de instantie",
        AccountsWords::UrlHint => "Bijvoorbeeld https://acme.systemprompt.io",
        AccountsWords::UrlPlaceholder => "https://",
        AccountsWords::UrlInsecure => "Gebruik https: gewoon http is alleen voor deze computer.",
        AccountsWords::UrlKnown => "Deze instantie staat al in je lijst.",
        AccountsWords::UrlMalformed => "Dat lijkt geen adres.",
        AccountsWords::Working => "Bezig…",
        AccountsWords::CmdCloseAdd => "Toevoegen sluiten",
        AccountsWords::CmdCheckUrl => "Adres controleren",
        AccountsWords::CmdConnect => "Inloggen op de nieuwe instantie",
        AccountsWords::CmdActivate => "Instantie actief maken",
        AccountsWords::CmdSignInAgain => "Opnieuw inloggen op instantie",
        AccountsWords::CmdCancelSignIn => "Aanmelding annuleren",
        AccountsWords::CmdRecheck => "Instantie opnieuw controleren",
        AccountsWords::CmdRename => "Instantie hernoemen",
        AccountsWords::CmdSaveRename => "Naam opslaan",
        AccountsWords::CmdCancelRename => "Hernoemen annuleren",
        AccountsWords::CmdMoveUp => "Instantie omhoog",
        AccountsWords::CmdMoveDown => "Instantie omlaag",
        AccountsWords::CmdMenu => "Acties voor instantie",
        AccountsWords::CmdCloseMenu => "Acties sluiten",
        AccountsWords::CmdRemove => "Instantie verwijderen",
        AccountsWords::CmdConfirmRemove => "Verwijderen bevestigen",
        AccountsWords::CmdCancelRemove => "Instantie behouden",
        AccountsWords::CmdRetry => "Instanties opnieuw laden",
        AccountsWords::CmdAsk => "Toegang tot instanties vragen",
        AccountsWords::CmdPill => "Instantiemenu tonen",
        AccountsWords::CmdClosePill => "Instantiemenu sluiten",
        AccountsWords::CmdInstances => "Instanties openen",
        AccountsWords::CmdDismiss => "Aanmeldmelding sluiten",
        AccountsWords::CmdRenew => "Sessie vernieuwen",
        AccountsWords::CmdNotNow => "Later herinneren",
        AccountsWords::EmptyTitle => "Nog geen instanties",
        AccountsWords::LineSynced => "{{status}} · {{synced}}",
        AccountsWords::SyncedJustNow => "Zojuist gesynchroniseerd",
        AccountsWords::SyncedMinutes => "{{count}} min geleden gesynchroniseerd",
        AccountsWords::SyncedHours => "{{count}} u geleden gesynchroniseerd",
        AccountsWords::SyncedAt => "Gesynchroniseerd om {{time}}",
    }
}
