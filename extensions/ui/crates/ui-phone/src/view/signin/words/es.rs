//! The sign-in card's lapse and refusal words in Spanish.

use super::PhoneSignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "La sesión terminó",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} cerró la sesión de este teléfono. Vuelve a iniciar sesión para continuar."
        },
        PhoneSignInWords::SignInAgain => "Volver a iniciar sesión",
        PhoneSignInWords::OtherInstance => "Usar otra instancia",
        PhoneSignInWords::DeniedTitle => "Esta cuenta no puede iniciar sesión aquí",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} rechazó el inicio de sesión. Pide acceso a tu administrador."
        },
        PhoneSignInWords::SignIn => "Iniciar sesión",
        PhoneSignInWords::TypeAddress => "Escribe la dirección de la instancia de tu organización.",
        PhoneSignInWords::InstanceAddress => "Dirección de la instancia",
        PhoneSignInWords::Continue => "Continuar",
        PhoneSignInWords::Managed => {
            "Tu organización administra este teléfono. Inicia sesión en {{address}}."
        },
        PhoneSignInWords::Stopped => "Inicio de sesión detenido",
        PhoneSignInWords::PairingCode => "Código de emparejamiento",
        PhoneSignInWords::TypeCodeInstead => "Escribir el código",
        PhoneSignInWords::EnterPairingCode => "Introduce el código de emparejamiento",
        PhoneSignInWords::CameraReason => {
            "La cámara lee el código que muestra tu ordenador. No se guarda nada más de lo que ve."
        },
        PhoneSignInWords::UseCamera => "Usar la cámara",
        PhoneSignInWords::PointCamera => "Apunta la cámara al código de tu ordenador.",
        PhoneSignInWords::Scanning => "Escaneando",
        PhoneSignInWords::CameraOff => "La cámara está desactivada para esta app",
        PhoneSignInWords::TypeShownCode => "Escribe el código que muestra tu ordenador.",
        PhoneSignInWords::Back => "Atrás",
        PhoneSignInWords::OpenDevices => {
            "En tu ordenador, abre Dispositivos en la instancia y escribe o escanea el código que muestra."
        },
        PhoneSignInWords::ScanCode => "Escanear el código",
        PhoneSignInWords::ContinueInBrowser => "Continuar en el navegador",
        PhoneSignInWords::UsePairingCode => "Usar un código de emparejamiento",
        PhoneSignInWords::SignInTo => "Iniciar sesión en {{instance}}",
        PhoneSignInWords::ChooseHow => "Elige cómo iniciar sesión.",
        PhoneSignInWords::FinishInBrowser => "Termina en el navegador",
        PhoneSignInWords::BrowserBody => {
            "Inicia sesión en {{instance}} en la hoja del navegador. Esta pantalla continúa cuando vuelva."
        },
        PhoneSignInWords::WaitingBrowser => "Esperando al navegador",
        PhoneSignInWords::OpenBrowserAgain => "Abrir el navegador de nuevo",
        PhoneSignInWords::SigningInAgain => "Iniciando tu sesión de nuevo",
        PhoneSignInWords::RestoringBody => {
            "Abriendo el inicio de sesión en {{instance}} que guarda este teléfono."
        },
        PhoneSignInWords::Restoring => "Restaurando el inicio de sesión",
        PhoneSignInWords::SignOut => "Cerrar sesión",
        PhoneSignInWords::NotSecureTitle => "Esta dirección no es segura",
        PhoneSignInWords::NotSecureBody => {
            "{{address}} usa HTTP sin cifrar, que esta app no permite. Usa la dirección https de la instancia."
        },
        PhoneSignInWords::OtherAddress => "Usar otra dirección",
        PhoneSignInWords::CertificateTitle => "Se rechazó el certificado de la instancia",
        PhoneSignInWords::CertificateBody => {
            "Este teléfono no confía en el certificado que presenta {{address}}. Consulta a tu administrador y vuelve a intentarlo."
        },
        PhoneSignInWords::TryAgain => "Reintentar",
        PhoneSignInWords::TooOld => {
            "Esta app es demasiado antigua para la instancia. Actualiza la app y luego inicia sesión."
        },
        PhoneSignInWords::Missing => {
            "Esta app no tiene lo que la instancia necesita en el teléfono: {{missing}}. Actualiza la app y luego inicia sesión."
        },
        PhoneSignInWords::CannotSignInHere => "Esta app no puede iniciar sesión aquí",
        PhoneSignInWords::WorkspaceNotLoaded => "Tu espacio de trabajo no se cargó",
        PhoneSignInWords::FirstSyncFailed => "La primera sincronización falló",
        PhoneSignInWords::NotAvailable => "El inicio de sesión no está disponible",
        PhoneSignInWords::PhoneCannot => "Este teléfono no puede iniciar sesión",
        PhoneSignInWords::AskOrSupported => {
            "Consulta a tu administrador o usa un dispositivo compatible."
        },
        PhoneSignInWords::GettingWorkspace => "Obteniendo tu espacio de trabajo",
        PhoneSignInWords::ReadingAllowed => {
            "Leyendo lo que esta instancia te permite hacer en el teléfono."
        },
        PhoneSignInWords::Syncing => "Sincronizando",
        PhoneSignInWords::Dismiss => "Descartar",
        PhoneSignInWords::TrustTitle => "Confiar en esta instancia",
        PhoneSignInWords::KeyChanged => "La clave de la instancia cambió",
        PhoneSignInWords::KeyChangedCause => {
            "La clave de firma de esta instancia ha cambiado, lo que puede significar que la instancia se reinstaló o que algo la está interceptando."
        },
        PhoneSignInWords::KeyChangedNext => {
            "Confía en ella solo si tu administrador dice que la clave se reemplazó."
        },
        PhoneSignInWords::OfferedKey => "Clave ofrecida",
        PhoneSignInWords::TrustedKey => "Clave de confianza",
        PhoneSignInWords::KeyBody => {
            "{{instance}} firma con esta clave la política que envía. Confía en ella si coincide con la huella que te dio tu administrador."
        },
        PhoneSignInWords::Trust => "Confiar",
        PhoneSignInWords::Cancel => "Cancelar",
        PhoneSignInWords::TrustNewKey => "Confiar en la nueva clave",
        PhoneSignInWords::UpdateTitle => "Actualiza esta app para iniciar sesión",
        PhoneSignInWords::ThisApp => "Esta app",
        PhoneSignInWords::Accepts => "La instancia acepta",
        PhoneSignInWords::GetUpdate => "Obtener la actualización",
        PhoneSignInWords::AskForUpdate => "Pide la actualización a tu administrador.",
        PhoneSignInWords::CheckAgain => "Comprobar de nuevo",
        PhoneSignInWords::UpdateBodyUnnamed => {
            "Esta instancia necesita una versión más reciente de esta app."
        },
        PhoneSignInWords::UpdateBody => {
            "{{instance}} necesita una versión más reciente de esta app."
        },
        PhoneSignInWords::OrLater => "{{floor}} o posterior",
        PhoneSignInWords::NamedValue => "{{name}}: {{value}}",
    }
}
