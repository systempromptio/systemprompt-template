//! What the Artifacts section says in Spanish.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Ampliar",
        ArtifactSay::Collapse => "Contraer",
        ArtifactSay::OpenInPane => "Abrir en el panel",
        ArtifactSay::Copy => "Copiar tabla",
        ArtifactSay::Copied => "Copiado",
        ArtifactSay::Filter => "Filtrar filas",
        ArtifactSay::ClearFilter => "Borrar filtro",
        ArtifactSay::NoMatch => "Ninguna fila coincide con el filtro.",
        ArtifactSay::SortedAsc => "Orden ascendente",
        ArtifactSay::SortedDesc => "Orden descendente",
        ArtifactSay::Submit => "Enviar",
        ArtifactSay::Sending => "Enviando",
        ArtifactSay::Sent => "Enviado",
        ArtifactSay::NotSent => "No se envió. Inténtalo de nuevo.",
        ArtifactSay::Stale => {
            "Este formulario tiene una versión más reciente. Revísalo y vuelve a enviarlo."
        },
        ArtifactSay::Withheld => "Aún no está disponible en este dispositivo.",
        ArtifactSay::Unreadable => "No se pudo leer el artefacto.",
        ArtifactSay::Retry => "Reintentar",
        ArtifactSay::Required => "Obligatorio",
        ArtifactSay::KindText => "Texto",
        ArtifactSay::KindTable => "Tabla",
        ArtifactSay::KindList => "Lista",
        ArtifactSay::KindChart => "Gráfico",
        ArtifactSay::KindForm => "Formulario",
        ArtifactSay::Version => "Versión {{n}}",
        ArtifactSay::Count => "{{n}} artefactos",
        ArtifactSay::CountOne => "1 artefacto",
        ArtifactSay::ListTitle => "Artefactos de este chat",
        ArtifactSay::Empty => "Aún no hay artefactos en este chat.",
        ArtifactSay::Loading => "Cargando",
        ArtifactSay::Edit => "Editar",
        ArtifactSay::Save => "Guardar",
        ArtifactSay::Cancel => "Cancelar",
        ArtifactSay::Saving => "Guardando",
        ArtifactSay::Saved => "Guardado",
        ArtifactSay::AddItem => "Añadir elemento",
        ArtifactSay::AddRow => "Añadir fila",
        ArtifactSay::RemoveItem => "Quitar elemento",
        ArtifactSay::RemoveRow => "Quitar fila",
        ArtifactSay::EditRow => "Editar fila",
        ArtifactSay::Tick => "Marcar",
        ArtifactSay::Untick => "Desmarcar",
        ArtifactSay::Versions => "Versión {{n}} · {{held}} guardadas",
        ArtifactSay::VersionsTitle => "Versiones",
        ArtifactSay::Preview => "Vista previa",
        other => more(other),
    }
}

const fn more(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Restore => "Restaurar",
        ArtifactSay::BackToLatest => "Volver a la última",
        ArtifactSay::ShowingVersion => "Mostrando la versión {{n}}",
        ArtifactSay::NotHeld => "No guardada en este dispositivo",
        ArtifactSay::Current => "Actual",
        ArtifactSay::KeptContext => "Artefactos guardados",
        ArtifactSay::KindMetrics => "Métricas",
        ArtifactSay::KindDashboard => "Panel",
        ArtifactSay::KindImage => "Imagen",
        ArtifactSay::StaleEdit => {
            "Cambió en otro lugar; tu edición se deshizo. Ahora es la versión {{n}}."
        },
        ArtifactSay::Unwritable => "No se pudo guardar tu edición; se deshizo.",
        ArtifactSay::Invalid => "Esa edición no encaja en este artefacto.",
        ArtifactSay::Untold => "Guardado, pero no se avisó al agente.",
        ArtifactSay::Dismiss => "Descartar",
        ArtifactSay::NestedBlock => "Un panel dentro de otro panel no se dibuja.",
        ArtifactSay::TellHead => "He editado «{{title}}» (versión {{n}})",
        ArtifactSay::TellTicked => "marqué «{{title}}»",
        ArtifactSay::TellUnticked => "desmarqué «{{title}}»",
        ArtifactSay::TellRenamed => "renombré «{{from}}» como «{{to}}»",
        ArtifactSay::TellAdded => "añadí «{{title}}»",
        ArtifactSay::TellRemoved => "quité «{{title}}»",
        ArtifactSay::TellCell => "puse {{column}} de {{row}} en «{{value}}»",
        ArtifactSay::TellRowAdded => "añadí una fila",
        ArtifactSay::TellRowRemoved => "quité la fila {{row}}",
        ArtifactSay::TellText => "reescribí el texto",
        ArtifactSay::TellRestored => "restauré la versión {{n}}",
        ArtifactSay::TellMore => "y {{n}} más",
        ArtifactSay::Keep => "Guardar",
        ArtifactSay::Keeping => "Guardando",
        ArtifactSay::KeptWord => "Guardado",
        ArtifactSay::KeepFailed => "No se guardó. Inténtalo de nuevo.",
        ArtifactSay::UpdateKept => "Actualizar la copia guardada",
        ArtifactSay::Pin => "Fijar",
        ArtifactSay::Unpin => "Soltar",
        ArtifactSay::OpenInDrive => "Abrir en Drive",
        ArtifactSay::Refresh => "Actualizar",
        ArtifactSay::DeclareLine => {
            "¿Dejar que este artefacto use {{tools}} en {{server}} en tu nombre?"
        },
        ArtifactSay::DeclareAllow | ArtifactSay::ConnectorAllow => "Permitir",
        ArtifactSay::DeclareNotNow => "Ahora no",
        ArtifactSay::Declaring => "Permitiendo",
        ArtifactSay::ConnectorLine => "¿Permitir {{server}} para este artefacto?",
        ArtifactSay::ConnectorDeny => "Denegar",
        ArtifactSay::ConnectorDenied => "El conector no está permitido para este artefacto.",
        ArtifactSay::BoundNoEdit => "Datos en vivo: una actualización reemplazaría tu edición.",
        ArtifactSay::MissingFields => "{{n}} campos no encontrados",
        other => rest(other),
    }
}

const fn rest(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::LiveReauth => "Tu sesión ha terminado.",
        ArtifactSay::LiveReauthNext => "Vuelve a iniciar sesión y pulsa Actualizar.",
        ArtifactSay::LiveNeedsReauth => "El conector necesita que vuelvas a iniciar sesión.",
        ArtifactSay::LiveNeedsReauthNext => {
            "Vuelve a iniciar sesión en el conector y pulsa Actualizar."
        },
        ArtifactSay::LiveNotConnected => "El conector no está conectado.",
        ArtifactSay::LiveNotConnectedNext => "Conecta {{server}} en Ajustes y pulsa Actualizar.",
        ArtifactSay::LiveBlocked => "Bloqueado por la política.",
        ArtifactSay::LiveBlockedNext => {
            "La política de esta instancia no deja a los artefactos usar esta herramienta. Pregunta a un administrador."
        },
        ArtifactSay::LiveApproval => "Esa aprobación ya se usó o ha caducado.",
        ArtifactSay::LiveApprovalNext => {
            "Vuelve a pedirla: pulsa Actualizar o ejecuta la acción otra vez."
        },
        ArtifactSay::LiveToolError => "La herramienta respondió con un error.",
        ArtifactSay::LiveToolErrorNext => {
            "La herramienta respondió con un error. Pide al agente que revise el enlace."
        },
        ArtifactSay::LiveUnavailable => "El conector no está disponible.",
        ArtifactSay::LiveUnavailableNext => {
            "El conector no está disponible ahora. Inténtalo más tarde."
        },
        ArtifactSay::LiveNotDeclared => "Este artefacto no tiene permiso para usar la herramienta.",
        ArtifactSay::LiveNotDeclaredNext => "Permítelo en la línea de arriba y pulsa Actualizar.",
        ArtifactSay::LiveNotWriter => "Solo quien puede editar este documento puede permitirlo.",
        ArtifactSay::LiveNotWriterNext => {
            "Pide al propietario del documento que lo abra y lo permita."
        },
        ArtifactSay::LiveConflict => "El documento cambió en otro lugar.",
        ArtifactSay::LiveConflictNext => "Vuelve a abrir el chat e inténtalo de nuevo.",
        ArtifactSay::LiveTooLarge => "La respuesta era demasiado grande.",
        ArtifactSay::LiveTooLargeNext => "Pide al agente que acote el enlace.",
        ArtifactSay::LiveInvalid => "La solicitud no fue aceptada.",
        ArtifactSay::LiveInvalidNext => "Pide al agente que revise el enlace.",
        ArtifactSay::LiveOffline => "Sin conexión con la instancia.",
        ArtifactSay::LiveOfflineNext => "Revisa tu conexión y pulsa Actualizar.",
        ArtifactSay::LiveFailed => "No funcionó.",
        ArtifactSay::LiveFailedNext => "Inténtalo más tarde.",
        ArtifactSay::LiveWithheld => {
            "Los datos en vivo aún no están disponibles en este dispositivo."
        },
        ArtifactSay::LiveWithheldNext => "Abre este artefacto en el escritorio.",
        ArtifactSay::LiveNotInManifest => {
            "Esta herramienta no está entre las que se permitieron al artefacto."
        },
        ArtifactSay::LiveNotInManifestNext => "Pide al agente que la proponga y permítela aquí.",
        ArtifactSay::LiveNoContext => "No se pudo registrar este chat en la instancia.",
        ArtifactSay::LiveNoContextNext => "Vuelve a iniciar sesión e inténtalo otra vez.",
        ArtifactSay::ActionRunning => "Ejecutando",
        ArtifactSay::ActionChanged => {
            "Esta acción cambió después de la pregunta. No se envió nada; elige No permitir y vuelve a pedirla."
        },
        ArtifactSay::KeptCount => "{{n}} guardados",
        ArtifactSay::More => "Más",
        _ => "",
    }
}
