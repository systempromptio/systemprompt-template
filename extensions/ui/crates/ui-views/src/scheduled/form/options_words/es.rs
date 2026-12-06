//! The routine form's option words in Spanish.

use super::OptionWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: OptionWords) -> &'static str {
    match key {
        OptionWords::Title => "Opciones",
        OptionWords::NotServed => "Esta app aún no guarda estas opciones.",
        OptionWords::Workspace => "Dónde trabaja",
        OptionWords::Folder => "Carpeta del proyecto",
        OptionWords::FolderNone => "No hay carpeta elegida.",
        OptionWords::FolderChoose => "Elegir carpeta",
        OptionWords::FolderChange => "Cambiar",
        OptionWords::FolderChoosing => "Eligiendo una carpeta.",
        OptionWords::FolderWithheld => "Esta app no puede elegir una carpeta aquí.",
        OptionWords::Repository => "Repositorio",
        OptionWords::RepositoryPlaceholder => "https://github.com/equipo/repo",
        OptionWords::Branch => "Rama o etiqueta",
        OptionWords::Size => "Tamaño",
        OptionWords::SizeStandard => "Estándar",
        OptionWords::SizeLarge => "Grande",
        OptionWords::SizeLargeUnavailable => "Grande aún no está disponible en tu nube.",
        OptionWords::Permissions => "Permisos",
        OptionWords::PermAsk => "Preguntarme",
        OptionWords::PermBypass => "No preguntar",
        OptionWords::PermBypassWarning => {
            "La tarea puede editar archivos y ejecutar comandos sin preguntarte."
        },
        OptionWords::Notify => "Avisarme",
        OptionWords::NotifyEvery => "En cada ejecución",
        OptionWords::NotifyFailures => "Solo cuando algo falla",
        OptionWords::NotifyNever => "Nunca",
        OptionWords::Connectors => "Conectores",
        OptionWords::ConnectorsHelp => {
            "Con una dirección, el secreto es su token. Sin ella, el secreto es la dirección."
        },
        OptionWords::ConnectorsEmpty => "No hay conectores.",
        OptionWords::ConnectorName => "Nombre",
        OptionWords::ConnectorUrl => "Dirección",
        OptionWords::ConnectorHeader => "Cabecera",
        OptionWords::ConnectorSecret | OptionWords::VariableSecret => "Secreto",
        OptionWords::AddConnector => "Añadir conector",
        OptionWords::Remove => "Quitar",
        OptionWords::Variables => "Secretos como variables",
        OptionWords::VariablesHelp => {
            "La tarea recibe cada uno como variable de entorno; su valor nunca aparece en el registro."
        },
        OptionWords::VariablesEmpty => "No hay variables.",
        OptionWords::VariableName => "Variable",
        OptionWords::AddVariable => "Añadir variable",
        OptionWords::NoSecrets => "Aún no tienes secretos. Añade uno en Credenciales.",
        OptionWords::Retry => "Reintentar una ejecución fallida",
        OptionWords::RetryHint => "Hasta cinco intentos, con unos minutos entre ellos.",
        OptionWords::RetryAttempts => "Intentos",
        OptionWords::RetryMinutes => "Minutos entre intentos",
        OptionWords::Check => "Comprobar antes de cada ejecución",
        OptionWords::CheckWithheld => {
            "Las comprobaciones previas aún no se ejecutan en este equipo."
        },
        OptionWords::Event => "Ejecutar con un evento MCP",
        OptionWords::EventServer => "Servidor MCP",
        OptionWords::EventName => "Evento",
        OptionWords::EventWithheld => "Ejecutar con un evento MCP aún no se ofrece aquí.",
        OptionWords::FieldOn => "Activado",
        OptionWords::ErrFolder => "Elige la carpeta en la que trabaja la tarea.",
        OptionWords::ErrRepository => "El repositorio debe empezar por https://.",
        OptionWords::ErrConnectorName => "Cada conector necesita un nombre.",
        OptionWords::ErrConnectorSecret => "Cada conector necesita un secreto.",
        OptionWords::ErrConnectorUrl => "La dirección de un conector debe empezar por https://.",
        OptionWords::ErrConnectorsRepeated => "{{names}}: más de un conector tiene este nombre.",
        OptionWords::ErrTooMany => "Como máximo {{max}}.",
        OptionWords::ErrVariableName => {
            "Las variables usan mayúsculas, dígitos y _, y no empiezan por un dígito."
        },
        OptionWords::ErrVariableSecret => "Cada variable necesita un secreto.",
        OptionWords::ErrVariablesRepeated => "{{names}}: más de una variable tiene este nombre.",
        OptionWords::ErrSize => "Grande aún no está disponible en tu nube: elige Estándar.",
        OptionWords::ErrRetryAttempts => "Una ejecución fallida se reintenta de 1 a 5 veces.",
        OptionWords::ErrRetryMinutes => "Los intentos van de 1 a 1440 minutos de separación.",
        OptionWords::ErrFieldRequired => "Este campo es obligatorio.",
        OptionWords::ErrFieldChoice => "Elige uno de los valores de la lista.",
        OptionWords::ErrFieldUnavailable => "No disponible: {{reason}}",
    }
}
