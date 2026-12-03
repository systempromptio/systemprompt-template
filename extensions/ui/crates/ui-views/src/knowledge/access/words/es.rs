//! The access panel's words in Spanish.

use super::AccessWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Title => "Acceso",
        W::LedeDocument => {
            "El Brain decide quién puede abrir y cambiar este documento. Tú: {{role}}."
        },
        W::LedeSpace => "El Brain decide quién puede abrir y cambiar este espacio. Tú: {{role}}.",
        W::Mirror => {
            "Solo lectura para todos aquí, porque el documento se refleja desde Git. El acceso de escritura se gestiona en el repositorio."
        },
        W::LevelNone => "Sin acceso",
        W::LevelRead => "Puede leer",
        W::LevelWrite => "Puede editar",
        W::LevelManage => "Puede gestionar",
        W::Inherited => "Heredado",
        W::Explicit => "Explícito",
        W::FromSpace => "De {{space}}",
        W::FromDoc => "Puesto en este documento",
        W::FromThisSpace => "Puesto en este espacio",
        W::KindUser => "Persona",
        W::KindRole => "Rol",
        W::KindGroup => "Grupo",
        W::LevelOf => "Acceso de {{group}}",
        W::Revoke => "Quitar el acceso",
        W::Explain => "¿Por qué?",
        W::ExplainOf => "Por qué {{name}} tiene este acceso",
        W::AddPerson => "Compartir con una persona",
        W::AddRole => "Compartir con un rol",
        W::AddGroup => "Compartir con un grupo",
        W::AddKind => "Con quién compartir: {{kind}}",
        W::AddField => "Nombra quién recibe acceso",
        W::Add => "Compartir",
        W::Pending => "Guardando",
        W::Failed => "El cambio no se guardó: {{cause}}",
        W::Dismiss => "Descartar",
        W::Empty => {
            "Nadie tiene acceso aquí todavía, aparte del propietario y los administradores."
        },
        W::Grants => "Quién tiene acceso",
        W::Loading => "Cargando quién tiene acceso",
        W::Offline => "Sin conexión: esto es quién tenía acceso en la última carga",
        W::RefusedTitle => "No puedes ver quién tiene acceso",
        W::RefusedCause => "Solo quienes pueden gestionar este documento ven su lista de acceso.",
        W::RefusedNext => "Pide ayuda a quien lo gestiona.",
        W::FailedTitle => "El acceso no se cargó",
        W::FailedNext => "Vuelve a intentarlo en un momento.",
        W::Retry => "Reintentar",
        W::ReadOnly => {
            "Puedes ver quién tiene acceso. Solo quienes pueden gestionar este documento lo cambian."
        },
        W::Inherit => "Heredar el acceso de {{from}}",
        W::InheritHint => "Quien tiene acceso a {{from}} también lo tiene aquí.",
        W::InheritOffTitle => "¿Dejar de heredar el acceso?",
        W::InheritOffText => {
            "{{name}} deja de tomar el acceso de {{from}}. Copia lo heredado para mantener a las mismas personas, o empieza solo con sus propios permisos."
        },
        W::InheritCopy => "Copiar el acceso heredado",
        W::InheritEmpty => "Empezar vacío",
        W::Cancel => "Cancelar",
        W::ExplainNone => "{{name}} no tiene acceso aquí.",
        W::ExplainLevel => "{{name}}: {{level}}",
        W::ExplainStep => "{{via}}: {{level}}",
        W::ViaOwn => "Concedido en este documento",
        W::ViaInherited => "Heredado de {{from}}",
        W::ViaRole => "Por el rol {{name}}",
        W::ViaGroup => "Por el grupo {{name}}",
        W::ViaOwner => "Es propietario del espacio",
        W::ViaAdmin => "Es administrador",
        W::ViaCut => "Sin acceso en {{from}} corta lo heredado",
        W::Close => "Cerrar",
        W::CmdRetry => "Volver a cargar el acceso",
        W::CmdLevels => "Cambiar el acceso de la entrada enfocada",
        W::CmdSetLevel => "Dejar la entrada enfocada en lectura",
        W::CmdRevoke => "Quitar el acceso de la entrada enfocada",
        W::CmdKinds => "Elegir con quién compartir",
        W::CmdAdd => "Compartir con quien se nombra",
        W::CmdInheritOn => "Volver a heredar el acceso",
        W::CmdInheritOff => "Dejar de heredar el acceso",
        W::CmdCancelInherit => "Seguir heredando el acceso",
        W::CmdExplain => "Explicar el acceso de la persona enfocada",
        W::CmdCloseExplain => "Cerrar la explicación del acceso",
        W::CmdDismiss => "Descartar el cambio fallido",
    }
}
