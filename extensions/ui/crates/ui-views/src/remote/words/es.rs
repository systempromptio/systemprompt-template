//! The remote control page's words in Spanish.

use super::RemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RemoteWords) -> &'static str {
    match key {
        RemoteWords::Title => "Control remoto",
        RemoteWords::Description => {
            "Usa la aplicación desde tu teléfono. El teléfono habla con este ordenador a través de tu instancia, cifrado de extremo a extremo: la instancia solo transmite lo que no puede leer."
        },
        RemoteWords::Loading => "Cargando el control remoto",
        RemoteWords::Unavailable => "El control remoto no está disponible ahora: {{reason}}",
        RemoteWords::Offline => {
            "Estás sin conexión: el control remoto vuelve cuando te reconectes."
        },
        RemoteWords::ToggleTitle => "Permitir que se conecten los teléfonos emparejados",
        RemoteWords::ToggleOff => {
            "Desactivado por defecto. Mientras está activado, la aplicación mantiene una conexión saliente con la instancia activa."
        },
        RemoteWords::ToggleOn => {
            "Activado. Un teléfono emparejado puede llegar a este ordenador mientras la aplicación está abierta."
        },
        RemoteWords::ConfirmTitle => "¿Activar el control remoto?",
        RemoteWords::ConfirmText => {
            "Un teléfono que emparejes puede leer y escribir tus sesiones, enviar instrucciones, cambiar el agente y el modelo, y responder a solicitudes de permiso y preguntas, como si fuera este ordenador. No puede abrir terminales, ejecutar comandos ni escribir archivos directamente. Puedes revocar un teléfono en cualquier momento."
        },
        RemoteWords::ConfirmOn => "Activar",
        RemoteWords::Cancel => "Cancelar",
        RemoteWords::RelayTitle => "Conexión",
        RemoteWords::RelayOff => "Desactivado",
        RemoteWords::RelayIdle => "Esperando una instancia activa con sesión iniciada",
        RemoteWords::RelayConnecting => "Conectando con {{instance}}…",
        RemoteWords::RelayConnected => "Conectado a través de {{instance}}",
        RemoteWords::RelayUnreachable => "No se puede llegar al relé de {{instance}}; reintentando",
        RemoteWords::RelayRefused => "{{instance}} rechazó el control remoto; reintentando",
        RemoteWords::RelayInsecure => "El almacenamiento seguro de este dispositivo está bloqueado",
        RemoteWords::RelayNotOffered => "{{instance}} no ofrece control remoto.",
        RemoteWords::ReasonNoRelay => "Esta instancia no ejecuta ningún relé.",
        RemoteWords::ReasonPolicy => "Tu organización lo ha desactivado.",
        RemoteWords::ReasonSignedOut => "Inicia sesión en la instancia para usarlo.",
        RemoteWords::Retry => "Reintentar",
        RemoteWords::Pair => "Emparejar un teléfono",
        RemoteWords::PairText => {
            "Escanea este código con la aplicación del teléfono, con sesión iniciada en {{instance}}, o escribe el código en Introducir el código manualmente. Funciona una sola vez."
        },
        RemoteWords::PairQr => "Código de emparejamiento",
        RemoteWords::PairCode => "Código para escribir: {{code}}",
        RemoteWords::PairCodeTitle => "Código para escribir",
        RemoteWords::PairExpires => "Deja de funcionar en {{time}}",
        RemoteWords::PairExpired => "Este código ha caducado. Crea uno nuevo.",
        RemoteWords::PairRefresh => "Código nuevo",
        RemoteWords::PairCreating => "Creando un código de emparejamiento",
        RemoteWords::PairFailed => {
            "La aplicación no pudo crear un código de emparejamiento: {{reason}}"
        },
        RemoteWords::PairRefused => "{{instance}} no te permite emparejar teléfonos.",
        RemoteWords::PairClose => "Listo",
        RemoteWords::PairCopy => "Copiar código",
        RemoteWords::PairCopied => "Copiado",
        RemoteWords::PairSteps => "En tu teléfono",
        RemoteWords::PairStepOpen => "1. Abre la aplicación e inicia sesión en {{instance}}.",
        RemoteWords::PairStepScan => "2. Elige Emparejar con un ordenador y escanea el código.",
        RemoteWords::PairStepCompare => {
            "3. Comprueba que el teléfono muestra la clave de este ordenador de abajo."
        },
        RemoteWords::DevicesTitle => "Teléfonos emparejados",
        RemoteWords::DevicesEmpty => {
            "Todavía no hay ningún teléfono emparejado con este ordenador."
        },
        RemoteWords::Online => "Conectado",
        RemoteWords::OfflineDevice => "No conectado",
        RemoteWords::LastSeen => "Visto por última vez {{time}}",
        RemoteWords::NeverSeen => "Sin ver desde el emparejamiento",
        RemoteWords::Paired => "Emparejado {{time}}",
        RemoteWords::Ios => "iPhone",
        RemoteWords::Android => "Android",
        RemoteWords::OtherPlatform => "Teléfono",
        RemoteWords::Rename => "Renombrar",
        RemoteWords::RenameField => "Nombre de {{name}}",
        RemoteWords::RenameSave => "Guardar",
        RemoteWords::RenameEmpty => "Ponle un nombre al teléfono.",
        RemoteWords::Revoke => "Revocar",
        RemoteWords::RevokeTitle => "¿Revocar {{name}}?",
        RemoteWords::RevokeText => {
            "El teléfono se desconecta al momento y tiene que volver a emparejarse para conectarse."
        },
        RemoteWords::RevokeAll => "Revocar todos",
        RemoteWords::RevokeAllTitle => "¿Revocar todos los teléfonos?",
        RemoteWords::RevokeAllText => {
            "Los {{count}} teléfonos se desconectan al momento y tienen que volver a emparejarse para conectarse."
        },
        RemoteWords::SecurityTitle => "Seguridad",
        RemoteWords::Fingerprint => "Clave de este ordenador: {{fingerprint}}",
        RemoteWords::FingerprintHint => {
            "Al emparejar, el teléfono muestra la misma clave. Si es distinta, detente y no emparejes."
        },
        RemoteWords::CanDo => {
            "Un teléfono puede leer y escribir tus sesiones, enviar instrucciones, cambiar el agente y el modelo, y responder a solicitudes de permiso y preguntas."
        },
        RemoteWords::CannotDo => {
            "No puede abrir terminales, ejecutar comandos ni escribir archivos directamente."
        },
        RemoteWords::KeyChangedTitle => "La clave de {{name}} ha cambiado",
        RemoteWords::KeyChangedText => {
            "El teléfono ya no demuestra que es el que emparejaste, así que no puede conectarse. Revócalo y vuelve a emparejarlo si lo restableciste tú."
        },
        RemoteWords::KeyChangedAck => "Entendido",
        RemoteWords::LiveTitle => "Un teléfono está usando una sesión",
        RemoteWords::LiveOne => "{{name}} está usando {{session}}",
        RemoteWords::LiveOpen => "Abrir sesión",
        RemoteWords::StopSharing => "Dejar de compartir",
        RemoteWords::CmdToggle => "Activar o desactivar el control remoto",
        RemoteWords::CmdConfirm => "Confirmar la activación del control remoto",
        RemoteWords::CmdCancel => "Cancelar la pregunta del control remoto",
        RemoteWords::CmdRetry => "Reconectar el control remoto",
        RemoteWords::CmdRefresh => "Crear un código de emparejamiento nuevo",
        RemoteWords::CmdClosePairing => "Cerrar el código de emparejamiento",
        RemoteWords::CmdCopy => "Copiar el código de emparejamiento",
        RemoteWords::CmdRename => "Renombrar el teléfono",
        RemoteWords::CmdSaveRename => "Guardar el nombre del teléfono",
        RemoteWords::CmdCancelRename => "Cancelar el cambio de nombre",
        RemoteWords::CmdRevoke => "Revocar el teléfono",
        RemoteWords::CmdRevokeAll => "Revocar todos los teléfonos",
        RemoteWords::CmdConfirmRevoke => "Confirmar la revocación",
        RemoteWords::CmdCancelRevoke => "Mantener el teléfono",
        RemoteWords::CmdAcknowledge => "Descartar el aviso de clave",
        RemoteWords::CmdOpenShared => "Abrir la sesión compartida",
        RemoteWords::CmdStopSharing => "Dejar de compartir la sesión",
        RemoteWords::PairTextUnnamed => {
            "Escanea este código con la aplicación del teléfono, con sesión iniciada en tu instancia, o escribe el código en Introducir el código manualmente. Funciona una sola vez."
        },
        RemoteWords::PairStepOpenUnnamed => {
            "1. Abre la aplicación e inicia sesión en tu instancia."
        },
        RemoteWords::RelayConnectingUnnamed => "Conectando con tu instancia…",
        RemoteWords::RelayConnectedUnnamed => "Conectado a través de tu instancia",
        RemoteWords::RelayNotOfferedUnnamed => "Esta instancia no ofrece control remoto.",
        RemoteWords::PairRefusedUnnamed => "Esta instancia no te permite emparejar teléfonos.",
        RemoteWords::RelayUnreachableUnnamed => {
            "No se puede contactar con el relé de tu instancia; reintentando"
        },
        RemoteWords::RelayRefusedUnnamed => "Tu instancia rechazó el control remoto; reintentando",
        RemoteWords::UnavailableTitle => "El control remoto no está disponible ahora",
        RemoteWords::PairNeedsRelay => {
            "El emparejamiento se abre cuando el control remoto está conectado a tu instancia."
        },
        RemoteWords::DevicesEmptyTitle => "Ningún teléfono emparejado",
        RemoteWords::LogTitle => "Registro de conexiones",
        RemoteWords::LogEmptyTitle => "Aún no hay conexiones",
        RemoteWords::LogEmpty => {
            "Cada vez que un teléfono emparejado se conecta, se desconecta o es rechazado, se anota aquí."
        },
        RemoteWords::LogMore => "Mostrar más",
        RemoteWords::CmdShowMoreLog => "Mostrar todo el registro de conexiones",
        RemoteWords::LogPaired => "{{name}} emparejado",
        RemoteWords::LogConnected => "{{name}} se conectó",
        RemoteWords::LogDisconnected => "{{name}} se desconectó",
        RemoteWords::LogRevoked => "{{name}} revocado",
        RemoteWords::LogRefused => "{{name}} rechazado",
        RemoteWords::LogOnce => "{{line}}, {{at}}",
        RemoteWords::LogTimes => "{{line}} {{count}} veces, {{from}} – {{to}}",
        RemoteWords::LogStamp => "{{date}}, {{time}}",
        RemoteWords::LogAm => "a. m.",
        RemoteWords::LogPm => "p. m.",
        RemoteWords::IndicatorOne => "{{name}} está conectado",
        RemoteWords::IndicatorMany => "{{count}} teléfonos están conectados",
    }
}
