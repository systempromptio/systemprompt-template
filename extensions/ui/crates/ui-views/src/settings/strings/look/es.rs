//! The settings sections' names and the appearance page's words in Spanish.

use super::LookWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: LookWords) -> &'static str {
    match key {
        LookWords::TabAccount => "Cuenta",
        LookWords::TabModels => "Modelos",
        LookWords::TabAgents => "Agentes",
        LookWords::TabServers => "Servidores",
        LookWords::TabPermissions => "Permisos",
        LookWords::TabShortcuts => "Atajos",
        LookWords::AboutAccount => {
            "Quién ha iniciado sesión, en qué instancia y bajo qué política funciona esta ventana."
        },
        LookWords::AboutModels => {
            "Los modelos que te ofrece esta instancia; el predeterminado inicia cada sesión nueva."
        },
        LookWords::AboutAgents => {
            "El agente con el que empieza cada sesión, los subagentes a los que puede llamar y tus habilidades."
        },
        LookWords::AboutServers => {
            "Los servidores MCP que inicia este proyecto y las herramientas que añaden."
        },
        LookWords::AboutPermissions => {
            "Lo que una herramienta puede hacer sin preguntar: cada regla permite, pregunta o deniega."
        },
        LookWords::AboutAppearance => {
            "La combinación de colores y el tema, el diseño de la conversación, el texto y el movimiento."
        },
        LookWords::AboutNotifications => {
            "Lo que llega a este dispositivo cuando la aplicación no está en primer plano."
        },
        LookWords::AboutShortcuts => "Todos los atajos de teclado, por acción o por tecla.",
        LookWords::AboutUpdates => {
            "La versión en uso, su canal y cómo llegan las nuevas versiones."
        },
        LookWords::AboutAbout => {
            "La versión, la compilación y el núcleo sobre los que funciona esta aplicación."
        },
        LookWords::Scheme => "Combinación de colores",
        LookWords::Brand => "Marca",
        LookWords::ColourTheme => "Tema de color",
        LookWords::GroupTheme => "Tema",
        LookWords::GroupLayout => "Diseño",
        LookWords::GroupConversation => "Conversación",
        LookWords::GroupText => "Texto",
        LookWords::GroupMotion => "Movimiento",
        LookWords::GroupLanguage => "Idioma",
        LookWords::AppLanguage => "Idioma de la aplicación",
        LookWords::Timeline => "Ancho de la conversación",
        LookWords::FollowUp => "Mensajes durante una ejecución",
        LookWords::CollapseLong => "Contraer mensajes largos",
        LookWords::CollapseLongAbout => {
            "Muestra el inicio de un mensaje largo, con opción de expandirlo"
        },
        LookWords::WrapCode => "Ajustar bloques de código",
        LookWords::WrapCodeAbout => {
            "Ajusta las líneas largas de código en lugar de desplazarte en horizontal"
        },
        LookWords::ShowAgent => "Mostrar agente",
        LookWords::ShowAgentAbout => "Muestra el nombre del agente en cada respuesta",
        LookWords::UiFont => "Fuente de la interfaz",
        LookWords::UiFontHint => {
            "Nombre de una familia tipográfica; déjalo vacío para usar la del tema"
        },
        LookWords::CodeFont => "Fuente del código",
        LookWords::CodeFontHint => {
            "Nombre de una familia monoespaciada; déjalo vacío para usar la del tema"
        },
        LookWords::ThemeFont => "Fuente del tema",
        LookWords::FontSize => "Tamaño de letra",
        LookWords::ChatSize => "Tamaño del texto del chat",
        LookWords::ChatNormal => "Normal",
        LookWords::ChatNormalAbout => "La conversación al tamaño del resto de la ventana",
        LookWords::ChatLargeAbout => {
            "La conversación un paso más grande; el resto de la ventana no cambia"
        },
        LookWords::ChatVeryLargeAbout => {
            "La conversación dos pasos más grande; el resto de la ventana no cambia"
        },
        LookWords::Zoom => "Zoom",
        LookWords::ReduceMotion => "Reducir movimiento",
        LookWords::Focused => "Estrecho",
        LookWords::FocusedAbout => "Una columna estrecha, la más cómoda para leer texto",
        LookWords::Comfortable => "Cómodo",
        LookWords::ComfortableAbout => "Espacio para texto y código uno al lado del otro",
        LookWords::Wide => "Ancho",
        LookWords::WideAbout => "La columna más ancha, para diffs y tablas",
        LookWords::Queue => "En cola",
        LookWords::QueueAbout => "Un mensaje enviado durante una ejecución espera a que termine",
        LookWords::Steer => "Redirigir",
        LookWords::SteerAbout => {
            "Un mensaje enviado durante una ejecución entra en el turno en curso"
        },
        LookWords::System => "Sistema",
        LookWords::SystemAbout => "Sigue el ajuste del sistema",
        LookWords::MotionOn => "Activado",
        LookWords::MotionOnAbout => "Reduce las animaciones al mínimo",
        LookWords::MotionOff => "Desactivado",
        LookWords::MotionOffAbout => "Muestra todas las animaciones",
        LookWords::SizeSmall => "Pequeño",
        LookWords::SizeDefault => "Predeterminado",
        LookWords::ChatLarge | LookWords::SizeLarge => "Grande",
        LookWords::SizeLarger => "Más grande",
        LookWords::ChatVeryLarge | LookWords::SizeLargest => "Muy grande",
        LookWords::ZoomPercent => "{{percent}} %",
        LookWords::Light => "Claro",
        LookWords::Dark => "Oscuro",
        LookWords::GroupSidebar => "Barra lateral",
        LookWords::SidebarAbout => {
            "Los destinos fijados aparecen en la barra lateral en este orden; el resto está en Más."
        },
        LookWords::SidebarMoveUp => "Subir",
        LookWords::SidebarMoveDown => "Bajar",
        LookWords::SidebarSettingsLocked => "Siempre al final",
        LookWords::SidebarSettings => "Ajustes",
    }
}
