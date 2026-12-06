//! The routine form's option words in French.

use super::OptionWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: OptionWords) -> &'static str {
    match key {
        OptionWords::Title => "Options",
        OptionWords::NotServed => "Cette app n’enregistre pas encore ces options.",
        OptionWords::Workspace => "Où elle travaille",
        OptionWords::Folder => "Dossier du projet",
        OptionWords::FolderNone => "Aucun dossier choisi.",
        OptionWords::FolderChoose => "Choisir un dossier",
        OptionWords::FolderChange => "Changer",
        OptionWords::FolderChoosing => "Choix d’un dossier.",
        OptionWords::FolderWithheld => "Cette app ne peut pas choisir de dossier ici.",
        OptionWords::Repository => "Dépôt",
        OptionWords::RepositoryPlaceholder => "https://github.com/equipe/depot",
        OptionWords::Branch => "Branche ou tag",
        OptionWords::Size => "Taille",
        OptionWords::SizeStandard => "Standard",
        OptionWords::SizeLarge => "Grande",
        OptionWords::SizeLargeUnavailable => "Grande n’est pas encore disponible sur votre cloud.",
        OptionWords::Permissions => "Autorisations",
        OptionWords::PermAsk => "Me demander",
        OptionWords::PermBypass => "Ne pas demander",
        OptionWords::PermBypassWarning => {
            "La tâche peut modifier des fichiers et lancer des commandes sans vous demander."
        },
        OptionWords::Notify => "M’avertir",
        OptionWords::NotifyEvery => "À chaque exécution",
        OptionWords::NotifyFailures => "Seulement en cas d’échec",
        OptionWords::NotifyNever => "Jamais",
        OptionWords::Connectors => "Connecteurs",
        OptionWords::ConnectorsHelp => {
            "Avec une adresse, le secret est son jeton. Sans adresse, le secret est l’adresse."
        },
        OptionWords::ConnectorsEmpty => "Aucun connecteur.",
        OptionWords::ConnectorName => "Nom",
        OptionWords::ConnectorUrl => "Adresse",
        OptionWords::ConnectorHeader => "En-tête",
        OptionWords::ConnectorSecret | OptionWords::VariableSecret => "Secret",
        OptionWords::AddConnector => "Ajouter un connecteur",
        OptionWords::Remove => "Retirer",
        OptionWords::Variables => "Secrets en variables",
        OptionWords::VariablesHelp => {
            "La tâche reçoit chacun comme variable d’environnement ; sa valeur n’apparaît jamais dans le journal."
        },
        OptionWords::VariablesEmpty => "Aucune variable.",
        OptionWords::VariableName => "Variable",
        OptionWords::AddVariable => "Ajouter une variable",
        OptionWords::NoSecrets => {
            "Vous n’avez pas encore de secret. Ajoutez-en un dans Identifiants."
        },
        OptionWords::Retry => "Réessayer une exécution échouée",
        OptionWords::RetryHint => "Jusqu’à cinq essais, à quelques minutes d’intervalle.",
        OptionWords::RetryAttempts => "Essais",
        OptionWords::RetryMinutes => "Minutes d’intervalle",
        OptionWords::Check => "Vérifier avant chaque exécution",
        OptionWords::CheckWithheld => {
            "Les vérifications avant exécution ne sont pas encore lancées sur cet ordinateur."
        },
        OptionWords::Event => "Lancer sur un événement MCP",
        OptionWords::EventServer => "Serveur MCP",
        OptionWords::EventName => "Événement",
        OptionWords::EventWithheld => {
            "Le lancement sur un événement MCP n’est pas encore proposé ici."
        },
        OptionWords::FieldOn => "Activé",
        OptionWords::ErrFolder => "Choisissez le dossier où la tâche travaille.",
        OptionWords::ErrRepository => "Le dépôt doit commencer par https://.",
        OptionWords::ErrConnectorName => "Chaque connecteur a besoin d’un nom.",
        OptionWords::ErrConnectorSecret => "Chaque connecteur a besoin d’un secret.",
        OptionWords::ErrConnectorUrl => "L’adresse d’un connecteur doit commencer par https://.",
        OptionWords::ErrConnectorsRepeated => "{{names}} : plusieurs connecteurs portent ce nom.",
        OptionWords::ErrTooMany => "Au plus {{max}}.",
        OptionWords::ErrVariableName => {
            "Les variables utilisent des majuscules, des chiffres et _, sans commencer par un chiffre."
        },
        OptionWords::ErrVariableSecret => "Chaque variable a besoin d’un secret.",
        OptionWords::ErrVariablesRepeated => "{{names}} : plusieurs variables portent ce nom.",
        OptionWords::ErrSize => {
            "Grande n’est pas encore disponible sur votre cloud : choisissez Standard."
        },
        OptionWords::ErrRetryAttempts => "Une exécution échouée est réessayée de 1 à 5 fois.",
        OptionWords::ErrRetryMinutes => "Les essais sont espacés de 1 à 1440 minutes.",
        OptionWords::ErrFieldRequired => "Ce champ est obligatoire.",
        OptionWords::ErrFieldChoice => "Choisissez l’une des valeurs proposées.",
        OptionWords::ErrFieldUnavailable => "Indisponible : {{reason}}",
    }
}
