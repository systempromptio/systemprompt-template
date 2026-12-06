//! The routine form's option words in Dutch.

use super::OptionWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: OptionWords) -> &'static str {
    match key {
        OptionWords::Title => "Opties",
        OptionWords::NotServed => "Deze app slaat deze opties nog niet op.",
        OptionWords::Workspace => "Waar het werkt",
        OptionWords::Folder => "Projectmap",
        OptionWords::FolderNone => "Geen map gekozen.",
        OptionWords::FolderChoose => "Map kiezen",
        OptionWords::FolderChange => "Wijzigen",
        OptionWords::FolderChoosing => "Een map kiezen.",
        OptionWords::FolderWithheld => "Deze app kan hier geen map kiezen.",
        OptionWords::Repository => "Repository",
        OptionWords::RepositoryPlaceholder => "https://github.com/ploeg/repository",
        OptionWords::Branch => "Branch of tag",
        OptionWords::Size => "Grootte",
        OptionWords::SizeStandard => "Standaard",
        OptionWords::SizeLarge => "Groot",
        OptionWords::SizeLargeUnavailable => "Groot is nog niet beschikbaar in je cloud.",
        OptionWords::Permissions => "Rechten",
        OptionWords::PermAsk => "Vraag het mij",
        OptionWords::PermBypass => "Niet vragen",
        OptionWords::PermBypassWarning => {
            "De taak kan bestanden bewerken en opdrachten uitvoeren zonder het je te vragen."
        },
        OptionWords::Notify => "Laat het me weten",
        OptionWords::NotifyEvery => "Bij elke run",
        OptionWords::NotifyFailures => "Alleen als er iets misgaat",
        OptionWords::NotifyNever => "Nooit",
        OptionWords::Connectors => "Connectors",
        OptionWords::ConnectorsHelp => {
            "Met een adres is het geheim de token. Zonder adres is het geheim het adres."
        },
        OptionWords::ConnectorsEmpty => "Geen connectors.",
        OptionWords::ConnectorName => "Naam",
        OptionWords::ConnectorUrl => "Adres",
        OptionWords::ConnectorHeader => "Header",
        OptionWords::ConnectorSecret | OptionWords::VariableSecret => "Geheim",
        OptionWords::AddConnector => "Connector toevoegen",
        OptionWords::Remove => "Verwijderen",
        OptionWords::Variables => "Geheimen als variabelen",
        OptionWords::VariablesHelp => {
            "De taak krijgt elk geheim als omgevingsvariabele; de waarde staat nooit in het logboek."
        },
        OptionWords::VariablesEmpty => "Geen variabelen.",
        OptionWords::VariableName => "Variabele",
        OptionWords::AddVariable => "Variabele toevoegen",
        OptionWords::NoSecrets => "Je hebt nog geen geheimen. Voeg er een toe bij Inloggegevens.",
        OptionWords::Retry => "Een mislukte run opnieuw proberen",
        OptionWords::RetryHint => "Tot vijf pogingen, enkele minuten uit elkaar.",
        OptionWords::RetryAttempts => "Pogingen",
        OptionWords::RetryMinutes => "Minuten ertussen",
        OptionWords::Check => "Controleren voor elke run",
        OptionWords::CheckWithheld => {
            "Controles voor een run worden op deze computer nog niet uitgevoerd."
        },
        OptionWords::Event => "Starten bij een MCP-gebeurtenis",
        OptionWords::EventServer => "MCP-server",
        OptionWords::EventName => "Gebeurtenis",
        OptionWords::EventWithheld => {
            "Starten bij een MCP-gebeurtenis wordt hier nog niet aangeboden."
        },
        OptionWords::FieldOn => "Aan",
        OptionWords::ErrFolder => "Kies de map waarin de taak werkt.",
        OptionWords::ErrRepository => "De repository moet met https:// beginnen.",
        OptionWords::ErrConnectorName => "Elke connector heeft een naam nodig.",
        OptionWords::ErrConnectorSecret => "Elke connector heeft een geheim nodig.",
        OptionWords::ErrConnectorUrl => "Het adres van een connector moet met https:// beginnen.",
        OptionWords::ErrConnectorsRepeated => "{{names}}: meer dan één connector heeft deze naam.",
        OptionWords::ErrTooMany => "Hoogstens {{max}}.",
        OptionWords::ErrVariableName => {
            "Variabelen gebruiken hoofdletters, cijfers en _, en beginnen niet met een cijfer."
        },
        OptionWords::ErrVariableSecret => "Elke variabele heeft een geheim nodig.",
        OptionWords::ErrVariablesRepeated => "{{names}}: meer dan één variabele heeft deze naam.",
        OptionWords::ErrSize => "Groot is nog niet beschikbaar in je cloud: kies Standaard.",
        OptionWords::ErrRetryAttempts => "Een mislukte run wordt 1 tot 5 keer opnieuw geprobeerd.",
        OptionWords::ErrRetryMinutes => "Pogingen liggen 1 tot 1440 minuten uit elkaar.",
        OptionWords::ErrFieldRequired => "Dit veld is verplicht.",
        OptionWords::ErrFieldChoice => "Kies een van de genoemde waarden.",
        OptionWords::ErrFieldUnavailable => "Niet beschikbaar: {{reason}}",
    }
}
