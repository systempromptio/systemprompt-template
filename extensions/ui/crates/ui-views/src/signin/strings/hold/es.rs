//! The sign-in holds' words and the flow's command names in Spanish.

use super::HoldWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: HoldWords) -> &'static str {
    match key {
        HoldWords::CmdBegin => "Empezar a iniciar sesión",
        HoldWords::CmdSubmit => "Comprobar la dirección de la instancia",
        HoldWords::CmdChoose => "Iniciar sesión en la instancia seleccionada",
        HoldWords::CmdBrowser => "Abrir la página de inicio de sesión",
        HoldWords::CmdCopy => "Copiar el código de inicio de sesión",
        HoldWords::CmdBack => "Volver un paso atrás",
        HoldWords::CmdRetry => "Volver a intentar iniciar sesión",
        HoldWords::CmdContinue => "Abrir la aplicación",
        HoldWords::CmdChooseBrowser => "Iniciar sesión con el navegador",
        HoldWords::CmdChoosePasskey => "Iniciar sesión con una llave de acceso",
        HoldWords::CmdChoosePairing => "Iniciar sesión con un código de vinculación",
        HoldWords::CmdScan => "Escanear el código de vinculación",
        HoldWords::CmdType => "Escribir el código de vinculación",
        HoldWords::CmdSubmitCode => "Comprobar el código de vinculación",
        HoldWords::CmdTrust => "Confiar en la clave de la instancia",
        HoldWords::CmdSignOut => "Cerrar sesión",
        HoldWords::CmdUpdate => "Obtener la actualización de la aplicación",
        HoldWords::CmdCancel => "Cancelar el inicio de sesión en el navegador",
        HoldWords::CmdFinish => "Terminar con esta instancia",
        HoldWords::Managed => "La instancia de tu organización",
        HoldWords::ManagedBody => {
            "Tu organización gestiona este dispositivo y ha fijado la instancia en la que inicia sesión."
        },
        HoldWords::Restoring => "Volviendo a iniciar tu sesión",
        HoldWords::Opening => "Abriendo el inicio de sesión",
        HoldWords::OptionsBody => {
            "Elige cómo iniciar sesión. Tu contraseña nunca pasa por esta aplicación."
        },
        HoldWords::Passkey => "Usar una llave de acceso",
        HoldWords::Pairing => "Usar un código de vinculación",
        HoldWords::PairingTitle => "Vincular este teléfono",
        HoldWords::CameraBody => {
            "La cámara lee el código de vinculación que muestra tu instancia. Nada de lo que ve se guarda ni se envía."
        },
        HoldWords::Scan => "Escanear el código",
        HoldWords::ScanAgain => "Volver a probar la cámara",
        HoldWords::TypeCode => "Escribir el código en su lugar",
        HoldWords::Scanning => "La cámara está abierta",
        HoldWords::ScanningBody => {
            "Apúntala al código de vinculación de la página de tu instancia."
        },
        HoldWords::CameraDenied => "Cámara no permitida",
        HoldWords::CameraDeniedCause => "Esta aplicación no puede usar la cámara",
        HoldWords::CameraDeniedNext => {
            "Permite la cámara en los ajustes del sistema o escribe el código."
        },
        HoldWords::CodeField => "Código de vinculación",
        HoldWords::CodeHint => "El código que muestra tu instancia, con letras y cifras.",
        HoldWords::CheckCode => "Comprobar el código",
        HoldWords::CheckingCode => "Comprobando el código",
        HoldWords::KeyTitle => "Confiar en esta instancia",
        HoldWords::KeyChanged => "La clave de la instancia cambió",
        HoldWords::KeyChangedCause => {
            "La clave de firma de esta instancia ha cambiado, lo que puede significar que se reinstaló o que algo la está interceptando"
        },
        HoldWords::KeyChangedNext => {
            "Confía en ella solo si tu administrador dice que la clave se sustituyó."
        },
        HoldWords::Offered => "Clave ofrecida",
        HoldWords::Pinned => "Clave de confianza",
        HoldWords::Trust => "Confiar",
        HoldWords::TrustNew => "Confiar en la clave nueva",
        HoldWords::SignOut => "Cerrar sesión",
        HoldWords::Sync => "Obteniendo tu política",
        HoldWords::SyncFailed => "Política no recibida",
        HoldWords::PinUnwritable => "Clave no guardada",
        HoldWords::BuildRefused => "A esta aplicación le faltan funciones",
        HoldWords::SignedOut => "Has cerrado sesión. Vuelve a iniciarla para continuar.",
        HoldWords::CredentialRefused => {
            "La instancia ya no acepta el inicio de sesión de este teléfono. Vuelve a iniciar sesión."
        },
        HoldWords::Options => "Iniciar sesión en {{instance}}",
        HoldWords::RestoringBody => "Restaurando tu sesión con {{instance}}.",
        HoldWords::KeyBody => {
            "{{instance}} firma con esta clave la política que envía. Confía en ella si coincide con la huella que te dio tu administrador."
        },
        HoldWords::KeyLine => "{{which}}: {{fingerprint}}",
        HoldWords::Syncing => "Obteniendo la política de {{instance}} para este teléfono.",
        HoldWords::BuildRefusedBody => {
            "{{instance}} requiere funciones que esta versión no incluye: {{missing}}"
        },
        HoldWords::BuildRefusedNext => {
            "Instala la versión que ofrece tu administrador e inicia sesión."
        },
        HoldWords::PinUnwritableCause => {
            "Este dispositivo no pudo guardar la clave de confianza en su almacén seguro"
        },
        HoldWords::PinUnwritableNext => {
            "Desbloquea o activa el almacén seguro y vuelve a intentarlo."
        },
        HoldWords::SyncUnreachable => "La instancia no respondió",
        HoldWords::SyncUnreachableNext => "Revisa tu conexión y vuelve a intentarlo.",
        HoldWords::SyncBadSignature => {
            "La firma de la política no coincide con la clave de confianza"
        },
        HoldWords::SyncBadSignatureNext => {
            "Vuelve a intentarlo; si falla otra vez, consulta a tu administrador."
        },
        HoldWords::SyncIncompatible => {
            "La política tiene un formato que esta aplicación no puede leer"
        },
        HoldWords::SyncIncompatibleNext => "Actualiza la aplicación y vuelve a intentarlo.",
        HoldWords::SyncRefused => "La instancia rechazó la solicitud de este teléfono",
        HoldWords::SyncRefusedNext => {
            "Cierra sesión y vuelve a iniciarla, o consulta a tu administrador."
        },
        HoldWords::SyncService => "La instancia no pudo indicar qué funciones admite",
        HoldWords::SyncServiceNext => "Vuelve a intentarlo en un momento.",
        HoldWords::SyncPinUnreadable => "No se pudo leer la clave de confianza del almacén seguro",
        HoldWords::SyncPinUnreadableNext => "Desbloquea el dispositivo y vuelve a intentarlo.",
        HoldWords::PairingWrong => {
            "La instancia no reconoce este código. Revísalo y vuelve a intentarlo."
        },
        HoldWords::PairingExpired => "Este código ha caducado. Pide uno nuevo a tu instancia.",
        HoldWords::PairingWaitOne => {
            "Demasiados intentos. Espera {{count}} segundo y vuelve a intentarlo."
        },
        HoldWords::PairingWaitOther => {
            "Demasiados intentos. Espera {{count}} segundos y vuelve a intentarlo."
        },
        HoldWords::PairingWaitMinute => {
            "Demasiados intentos. Espera un minuto y vuelve a intentarlo."
        },
    }
}
