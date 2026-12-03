//! The sign-in flow's words in Spanish.

use super::SignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: SignInWords) -> &'static str {
    match key {
        SignInWords::Flow => "Iniciar sesión",
        SignInWords::Welcome => "Te damos la bienvenida a Enterprise Demo",
        SignInWords::WelcomeBody => {
            "Inicia sesión en la instancia de tu organización para empezar una sesión gobernada."
        },
        SignInWords::Begin => "Empezar",
        SignInWords::Instance => "Tu instancia",
        SignInWords::Address => "Dirección de la instancia",
        SignInWords::AddressHelp => "La dirección que te dio tu administrador.",
        SignInWords::Known => "Usadas en este dispositivo",
        SignInWords::Continue => "Continuar",
        SignInWords::Checking => "Comprobando la instancia",
        SignInWords::Browser => "Inicia sesión con tu navegador",
        SignInWords::OpenBrowser => "Abrir el navegador",
        SignInWords::Waiting => "Esperando al navegador",
        SignInWords::WaitingBody => {
            "Termina de iniciar sesión en la página que se abrió. Esta ventana avanzará sola."
        },
        SignInWords::Code => "Tu código",
        SignInWords::CodeBody => {
            "Introduce este código en la página de inicio de sesión cuando te lo pida."
        },
        SignInWords::Copy => "Copiar el código",
        SignInWords::Back => "Atrás",
        SignInWords::Success => "Sesión iniciada",
        SignInWords::OpenApp => "Abrir Enterprise Demo",
        SignInWords::Retry => "Reintentar",
        SignInWords::Other => "Usar otra instancia",
        SignInWords::BrowserBody => {
            "{{instance}} te identifica en una página de tu navegador, así que tu contraseña nunca pasa por esta aplicación."
        },
        SignInWords::SuccessBody => {
            "Has iniciado sesión en {{instance}}. Su política rige ahora cada sesión aquí."
        },
        SignInWords::AddressEmpty => "Introduce una dirección, como acme.systemprompt.io.",
        SignInWords::AddressNotAnInstance => {
            "Ninguna instancia responde en esta dirección. Revisa cómo está escrita o pídesela a tu administrador."
        },
        SignInWords::UnreachableTitle => "Instancia inaccesible",
        SignInWords::UnreachableCause => "{{address}} no respondió",
        SignInWords::UnreachableNext => "Revisa la dirección y tu conexión y vuelve a intentarlo.",
        SignInWords::RefusedTitle => "Inicio de sesión rechazado",
        SignInWords::RefusedCause => "La instancia no aceptó este inicio de sesión",
        SignInWords::RefusedNext => {
            "Vuelve a intentarlo o pide a tu administrador que revise tu cuenta."
        },
        SignInWords::ExpiredTitle => "Código caducado",
        SignInWords::ExpiredCause => "El inicio de sesión duró más que la validez del código",
        SignInWords::ExpiredNext => "Vuelve a intentarlo para obtener un código nuevo.",
        SignInWords::OfflineTitle => "Sin conexión",
        SignInWords::OfflineCause => "Este dispositivo no tiene conexión",
        SignInWords::OfflineNext => {
            "Conéctate a una red; el proceso continuará cuando vuelvas a intentarlo."
        },
        SignInWords::IncompatibleTitle => "Hace falta actualizar",
        SignInWords::IncompatibleCause => {
            "Esta aplicación es más antigua de lo que admite la instancia"
        },
        SignInWords::IncompatibleNext => {
            "Instala la versión más reciente de esta aplicación e inicia sesión."
        },
        SignInWords::RateLimitedTitle => "Demasiados intentos",
        SignInWords::RateLimitedCause => "La instancia pidió a este dispositivo que espere",
        SignInWords::RateLimitedNext => "Espera un minuto y vuelve a intentarlo.",
        SignInWords::InsecureTitle => "No hay un lugar seguro para guardar la sesión",
        SignInWords::InsecureCause => {
            "El almacén seguro de este dispositivo (el llavero del sistema) está bloqueado o no disponible"
        },
        SignInWords::InsecureNext => {
            "Desbloquea o activa el llavero del sistema y vuelve a intentarlo."
        },
        SignInWords::NoHostTitle => "Aquí no hay inicio de sesión de escritorio",
        SignInWords::NoHostCause => "Esta instancia no ofrece la aplicación de escritorio",
        SignInWords::NoHostNext => {
            "Introduce la dirección de una instancia que sí la ofrezca o pide a tu administrador que la active."
        },
        SignInWords::NotEnabledTitle => "No está activada para ti",
        SignInWords::NotEnabledCause => {
            "Esta instancia no ha activado la aplicación de escritorio para tu cuenta"
        },
        SignInWords::NotEnabledNext => {
            "Pide a tu administrador que la active para ti y vuelve a intentarlo."
        },
        SignInWords::UnexpectedTitle => "Inicio de sesión detenido",
        SignInWords::UnexpectedCause => "No se pudo guardar la sesión en este dispositivo",
        SignInWords::UnexpectedNext => {
            "Vuelve a intentarlo; si se detiene otra vez, consulta a tu administrador."
        },
        SignInWords::CleartextTitle => "Dirección sin cifrar rechazada",
        SignInWords::CleartextCause => {
            "{{address}} es una dirección http sin cifrar, a la que esta aplicación no envía inicios de sesión"
        },
        SignInWords::CleartextNext => "Introduce la dirección https de la instancia.",
        SignInWords::CertificateTitle => "Certificado rechazado",
        SignInWords::CertificateCause => {
            "{{address}} presentó un certificado en el que este dispositivo no confía"
        },
        SignInWords::CertificateNext => {
            "Revisa la dirección o pregunta a tu administrador por el certificado de la instancia."
        },
        SignInWords::UpdateFailedTitle => "Actualización detenida",
        SignInWords::UpdateFailedNext => {
            "Si se detiene otra vez, pide la actualización a tu administrador."
        },
        SignInWords::Fact => "{{label}}: {{value}}",
        SignInWords::Sentence => "{{cause}}.",
        SignInWords::CauseAndNext => "{{cause}}. {{next}}",
        SignInWords::Update => "Obtener la actualización",
        SignInWords::UpdateTitle => "Actualiza esta aplicación para iniciar sesión",
        SignInWords::Updating => "Actualizando esta aplicación",
        SignInWords::ThisApp => "Esta aplicación",
        SignInWords::InstanceAccepts => "La instancia acepta",
        SignInWords::CheckAgain => "Comprobar de nuevo",
        SignInWords::AskAdmin => "Pide la actualización a tu administrador.",
        SignInWords::UpdatingFetching => {
            "Descargando la actualización desde tu instancia. La aplicación se reiniciará sola."
        },
        SignInWords::UpdatingPercent => {
            "Descargando y comprobando la actualización ({{percent}} %). La aplicación se reiniciará sola."
        },
        SignInWords::OrLater => "{{floor}} o posterior",
        SignInWords::PitchHead => "Un solo sistema de IA, allí donde trabajes.",
        SignInWords::PitchIntegrated => {
            "Integrado. Un inicio de sesión y una política en escritorio, móvil, web y terminal."
        },
        SignInWords::PitchPersonal => "Personal. Tus modelos, tus habilidades, tus agentes.",
        SignInWords::PitchSecure => "Seguro. Comprobado antes de ejecutarse, registrado después.",
        SignInWords::BrandFoot => {
            "Enterprise Demo {{version}} · Versión de demostración, con licencia de systemprompt.io"
        },
        SignInWords::Cancel => "Cancelar",
        SignInWords::DeniedTitle => "Rechazado en el navegador",
        SignInWords::DeniedCause => "Se ha rechazado el inicio de sesión en el navegador",
        SignInWords::DeniedNext => {
            "Vuelve a intentarlo y acepta el inicio de sesión en la página que se abre."
        },
        SignInWords::AccountsTitle => "Cuentas no cargadas",
        SignInWords::AccountsCause => {
            "Esta aplicación no ha podido cargar las cuentas guardadas en este dispositivo"
        },
        SignInWords::AccountsNext => "Vuelve a intentarlo.",
        SignInWords::Choose => "Elige una instancia",
        SignInWords::ChooseBody => {
            "Elige la instancia con la que trabaja este espacio. Puedes añadir más después en Ajustes."
        },
        SignInWords::ChooseList => "Instancia",
        SignInWords::Finish => "Terminar",
        SignInWords::Finalizing => "Terminando la configuración",
        SignInWords::FinalizingBody => "Sincronizando tus skills y agentes ({{synced}}/{{total}})",
        SignInWords::SkillsOne => "{{count}} skill",
        SignInWords::SkillsOther => "{{count}} skills",
        SignInWords::AgentsOne => "{{count}} agente",
        SignInWords::AgentsOther => "{{count}} agentes",
        SignInWords::ServersOne => "{{count}} servidor MCP",
        SignInWords::ServersOther => "{{count}} servidores MCP",
        SignInWords::Counts => "{{skills}} · {{agents}} · {{servers}}",
    }
}
