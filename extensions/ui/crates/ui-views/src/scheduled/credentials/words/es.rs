//! The credentials pane's words in Spanish.

use super::CredentialsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: CredentialsWords) -> &'static str {
    match key {
        CredentialsWords::Title => "Credenciales",
        CredentialsWords::Description => {
            "Las credenciales que usan tus rutinas para clonar un repositorio o llegar a un servidor MCP. Un secreto no se vuelve a mostrar una vez guardado."
        },
        CredentialsWords::Saved => "Tus credenciales · {{count}}",
        CredentialsWords::Empty => "Aún no hay credenciales guardadas.",
        CredentialsWords::Loading => "Leyendo tus credenciales.",
        CredentialsWords::Offline => {
            "Estás sin conexión. Tus credenciales se mostrarán cuando vuelvas."
        },
        CredentialsWords::Refused => "No permitido: {{reason}}",
        CredentialsWords::Failed => "No se pudieron leer tus credenciales: {{cause}}",
        CredentialsWords::Retry => "Reintentar",
        CredentialsWords::Managed => "Gestionada",
        CredentialsWords::ManagedHint => {
            "Gestionada por ti con tu inicio de sesión. No se puede revocar aquí."
        },
        CredentialsWords::Add => "Añadir una credencial",
        CredentialsWords::Kind => "Tipo de credencial",
        CredentialsWords::TypeGit => "Token de Git",
        CredentialsWords::TypeGitHint => {
            "Clona un repositorio por HTTPS. Un token de acceso personal con lectura (escritura si la rutina hace push)."
        },
        CredentialsWords::TypeMcp => "Token de servidor MCP",
        CredentialsWords::TypeMcpHint => {
            "Permite a una rutina llegar a un servidor MCP que pide una clave. Un token, sin espacios."
        },
        CredentialsWords::TypeUrl => "Dirección de servidor MCP",
        CredentialsWords::TypeUrlHint => {
            "La dirección completa de un servidor MCP cuya clave va en la URL. Una URL https, sin espacios."
        },
        CredentialsWords::TypeGeneric => "Otro secreto",
        CredentialsWords::TypeGenericHint => {
            "Cualquier otro secreto que necesite una rutina, como variable de entorno. Al menos 6 caracteres."
        },
        CredentialsWords::Label => "Nombre",
        CredentialsWords::LabelHint => {
            "Letras, dígitos, puntos, guiones y guiones bajos; empieza por letra o dígito; hasta 63 caracteres. Las rutinas usan la credencial con este nombre."
        },
        CredentialsWords::Secret => "Valor secreto",
        CredentialsWords::SecretHint => "No se vuelve a mostrar.",
        CredentialsWords::Save => "Guardar credencial",
        CredentialsWords::Saving => "Guardando",
        CredentialsWords::Close => "Cerrar",
        CredentialsWords::Revoke => "Revocar",
        CredentialsWords::RevokeTitle => "¿Revocar {{name}}?",
        CredentialsWords::RevokeText => {
            "Las rutinas que usan esta credencial fallarán hasta que la guardes de nuevo."
        },
        CredentialsWords::ReplaceTitle => "{{name}} ya existe ({{type}}). ¿Reemplazar su valor?",
        CredentialsWords::ReplaceText => {
            "Las rutinas que la usan obtienen el nuevo valor desde su próxima ejecución."
        },
        CredentialsWords::Replace => "Reemplazar",
        CredentialsWords::Keep => "Conservarla",
        CredentialsWords::ExistsOther => {
            "{{name}} ya está guardada como {{type}}. Revócala primero o elige otro nombre."
        },
        CredentialsWords::Expired => "Caducada: guárdala de nuevo",
        CredentialsWords::Missing => "Falta: guárdala de nuevo",
        CredentialsWords::Renew => "Guardar de nuevo",
        CredentialsWords::Grant => "Conceder a una rutina",
        CredentialsWords::GrantTitle => "Conceder {{name}} a una rutina",
        CredentialsWords::GrantNone => "No hay ninguna rutina a la que concederla.",
        CredentialsWords::UsedBy => "Usada por {{names}}",
        CredentialsWords::Unused => "No la usa ninguna rutina",
        CredentialsWords::Fault => "No guardada: {{cause}}",
        CredentialsWords::NameEmpty => "Escribe un nombre.",
        CredentialsWords::NameLong => "Como máximo 63 caracteres.",
        CredentialsWords::NameStart => "Empieza por una letra o un dígito.",
        CredentialsWords::NameChars => "Solo letras, dígitos, puntos, guiones y guiones bajos.",
        CredentialsWords::ValueEmpty => "Escribe el valor secreto.",
        CredentialsWords::ValueLong => "Como máximo 4096 caracteres.",
        CredentialsWords::ValueSpaces => "Un token MCP no tiene espacios.",
        CredentialsWords::ValueUrl => "Una dirección MCP es una URL https, sin espacios.",
        CredentialsWords::ValueShort => "Al menos 6 caracteres.",
        CredentialsWords::CmdAdd => "Añadir una nueva credencial",
        CredentialsWords::CmdCloseAdd => "Cerrar la nueva credencial",
        CredentialsWords::CmdGit => "Que sea un token de Git",
        CredentialsWords::CmdSave => "Guardar la credencial",
        CredentialsWords::CmdReplace => "Reemplazar el valor guardado",
        CredentialsWords::CmdRevoke => "Revocar la credencial enfocada",
        CredentialsWords::CmdConfirmRevoke => "Confirmar la revocación",
        CredentialsWords::CmdRenew => "Guardar de nuevo la credencial enfocada",
        CredentialsWords::CmdGrant => "Conceder la credencial enfocada a una rutina",
        CredentialsWords::CmdGrantTo => "Concederla a la rutina enfocada",
        CredentialsWords::CmdDismiss => "Cerrar la pregunta",
        CredentialsWords::CmdRetry => "Volver a leer las credenciales",
    }
}
