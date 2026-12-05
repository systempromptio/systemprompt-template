//! What went wrong on the phone, in Spanish.

use super::FaultWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: FaultWords) -> &'static str {
    match key {
        FaultWords::CredentialRefused => {
            "La instancia ya no acepta este inicio de sesión. Vuelve a iniciar sesión."
        },
        FaultWords::Forbidden => "La instancia no te lo permite.",
        FaultWords::PolicyDenied => {
            "Una política de la instancia lo ha rechazado. Consulta a tu administrador."
        },
        FaultWords::NotFound => "La instancia ya no lo tiene.",
        FaultWords::Limit => "Un límite de la instancia lo ha rechazado.",
        FaultWords::BelowMinimumVersion => {
            "Esta app es más antigua de lo que acepta la instancia. Actualízala."
        },
        FaultWords::Network => "No se ha podido contactar con la instancia.",
        FaultWords::ProtocolStatus => "La instancia ha respondido con un error ({{status}}).",
        FaultWords::Protocol => "La instancia ha respondido de una forma que esta app no entiende.",
        FaultWords::NoSecureStorage => {
            "Este dispositivo no tiene un almacenamiento seguro donde la app pueda guardar la sesión."
        },
        FaultWords::SignedOut => "Has cerrado sesión. Vuelve a iniciar sesión.",
        FaultWords::NotOnPhone => "La instancia no ofrece esto en el teléfono.",
        FaultWords::AddressUnusable => {
            "Eso no es una dirección. Escribe la dirección de la instancia, como acme.systemprompt.io."
        },
        FaultWords::NotAnInstance => {
            "Ninguna instancia responde en esa dirección. Compruébala e inténtalo de nuevo."
        },
        FaultWords::Unreachable => {
            "No se ha podido contactar con la instancia. Comprueba la conexión e inténtalo de nuevo."
        },
        FaultWords::Incompatible => {
            "Esta app no puede iniciar sesión en esa instancia. Actualiza la app."
        },
        FaultWords::Locked => {
            "Tu organización limita este teléfono a {{instance}}. Inicia sesión allí."
        },
        FaultWords::OutOfStep => "El inicio de sesión se ha desincronizado. Empieza de nuevo.",
        FaultWords::ForeignRedirect => "El navegador ha vuelto desde otro sitio. Empieza de nuevo.",
        FaultWords::SignInRefused => {
            "La instancia ha rechazado el inicio de sesión. Inténtalo de nuevo o consulta a tu administrador."
        },
        FaultWords::CodeExpired => {
            "Ese código ha caducado o ya se ha usado. Consigue uno nuevo e inténtalo de nuevo."
        },
        FaultWords::CodeRejected => "Ese código nunca se emitió. Compruébalo e inténtalo de nuevo.",
        FaultWords::RateLimited => "Demasiados intentos. Espera un minuto e inténtalo de nuevo.",
        FaultWords::Passkey => {
            "El inicio de sesión con llave de acceso no ha terminado. Usa el navegador."
        },
        FaultWords::Vault => "Este teléfono no ha podido guardar la sesión de forma segura.",
        FaultWords::NothingKept => "No hay nada guardado que restaurar. Inicia sesión.",
        FaultWords::CertificateRefused => {
            "Se ha rechazado el certificado de la instancia. Consulta a tu administrador."
        },
        FaultWords::PolicyUnsigned => {
            "La política de la instancia no llevaba su firma. Consulta a tu administrador."
        },
        FaultWords::PolicyUnreadable => {
            "Esta app no puede leer la política de la instancia. Actualiza la app."
        },
        FaultWords::PolicyRefused => {
            "La instancia se ha negado a enviar su política. Vuelve a iniciar sesión o consulta a tu administrador."
        },
        FaultWords::ModesUnknown => {
            "La instancia no ha podido decir qué puede hacer este teléfono. Inténtalo de nuevo."
        },
        FaultWords::KeyNotKept => {
            "Este teléfono no ha podido guardar la clave de la instancia de forma segura."
        },
        FaultWords::PolicyStale => {
            "No se ha podido contactar con la instancia; se aplica la última política que envió."
        },
        FaultWords::AttachmentUploading => "Un adjunto aún se está subiendo. Envía cuando termine.",
        FaultWords::AttachmentRefused => "Se ha rechazado un adjunto. Quítalo para enviar.",
        FaultWords::AttachmentsFirstOnly => "Los adjuntos solo van con el primer mensaje.",
        FaultWords::AgentStopped => "El agente se ha detenido antes de terminar.",
        FaultWords::AgentNotStarted => {
            "La instancia no ha podido iniciar el agente en su entorno aislado."
        },
        FaultWords::AgentTimedOut => "El agente no ha respondido a tiempo.",
        FaultWords::WroteTooMuch => "El agente ha escrito más de lo que permite la sesión.",
        FaultWords::SessionError => "La sesión se ha detenido con un error.",
        FaultWords::RemoteUserAtLimit => {
            "Ya tienes tantas sesiones remotas como se permite; termina una para iniciar otra."
        },
        FaultWords::RemoteNodeAtLimit => {
            "La instancia ejecuta tantas sesiones remotas como puede; inténtalo de nuevo en breve."
        },
        FaultWords::RemoteNotRunning => "Esta sesión ya no se está ejecutando.",
        FaultWords::RemoteOtherNode => {
            "Esta sesión se guarda en otro servidor de la instancia; inténtalo de nuevo en breve."
        },
        FaultWords::NoReply => "La sesión ha terminado sin respuesta.",
        FaultWords::RunsNotOnPhone => "No se pueden iniciar ejecuciones desde el teléfono.",
        FaultWords::RemoteNotEnabled => {
            "Las ejecuciones remotas no están activadas en esta instancia."
        },
        FaultWords::NoSandbox => "La instancia no tiene un entorno aislado donde ejecutar.",
        FaultWords::RemoteOffByInstance => "La instancia ha desactivado las ejecuciones remotas.",
        FaultWords::RemoteOffByAdmin => "Tu administrador ha desactivado las ejecuciones remotas.",
        FaultWords::RunStarted => "La ejecución ha comenzado.",
        FaultWords::DictationUnavailable => "El dictado no está disponible en este teléfono.",
        FaultWords::DictationNoMic => {
            "El dictado necesita el micrófono. Permítelo en los ajustes del teléfono."
        },
        FaultWords::PushTokenUnusable => {
            "El teléfono ha dado un token de notificaciones que la app no puede usar."
        },
    }
}
