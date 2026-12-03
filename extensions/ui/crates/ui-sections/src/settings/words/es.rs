//! What the Settings section says in Spanish.

use super::SettingsSay;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: SettingsSay) -> &'static str {
    match key {
        SettingsSay::SecAccount => "Cuenta e instancia",
        SettingsSay::SecModels => "Modelos y proveedores",
        SettingsSay::SecAgents => "Agentes y habilidades",
        SettingsSay::SecServers => "Servidores MCP",
        SettingsSay::SecPermissions => "Reglas de permisos",
        SettingsSay::SecAppearance => "Apariencia",
        SettingsSay::SecNotifications => "Notificaciones",
        SettingsSay::SecShortcuts => "Atajos de teclado",
        SettingsSay::SecUpdates => "Actualizaciones",
        SettingsSay::SecAbout => "Acerca de",
        SettingsSay::ThisWindow => "esta ventana",
        SettingsSay::ThisPhone => "este teléfono",
        SettingsSay::NoModels => {
            "Los modelos que ofrece la instancia aún no se muestran en {{device}}. Cada agente usa el modelo que le asigna la instancia."
        },
        SettingsSay::NoDefaultModel => {
            "Aún no se puede elegir un modelo predeterminado en {{device}}."
        },
        SettingsSay::NoAgents => "Los agentes de la instancia aún no se muestran en {{device}}.",
        SettingsSay::NoDefaultAgent => {
            "Aún no se puede elegir un agente predeterminado en {{device}}. Elige el agente al empezar un chat."
        },
        SettingsSay::NoServers => {
            "Los servidores MCP se ejecutan en la instancia o en un ordenador, nunca en {{device}}. La lista de la instancia aún no llega a {{device}}."
        },
        SettingsSay::NoPolicy => {
            "La política se define en la instancia y aún no se muestra en {{device}}."
        },
        SettingsSay::NoApprovalDefault => {
            "La política de la instancia decide qué hace una llamada a una herramienta; no se puede cambiar en {{device}}."
        },
        SettingsSay::NoScheme => "La combinación de colores aún no se puede cambiar en {{device}}.",
        SettingsSay::NoColourTheme => "El tema de color aún no se puede cambiar en {{device}}.",
        SettingsSay::NoTextSize => "El tamaño de letra aún no se puede cambiar en {{device}}.",
        SettingsSay::NoMotion => {
            "El movimiento sigue el ajuste del sistema en {{device}} y aún no se puede cambiar aquí."
        },
        SettingsSay::NoLanguage => {
            "El idioma sigue el del sistema en {{device}} y aún no se puede cambiar aquí."
        },
        SettingsSay::NoPush => "Las notificaciones de la aplicación no llegan a {{device}}.",
        SettingsSay::NoCategories => {
            "Todos los tipos de notificación llegan juntos a {{device}}; aún no se puede elegir entre ellos."
        },
        SettingsSay::NoInstances => "No se pudieron mostrar las instancias que conoce {{device}}.",
        SettingsSay::NoAddInstance => {
            "En {{device}} solo se guarda una instancia a la vez. Cierra sesión y luego inicia sesión en la otra instancia."
        },
        SettingsSay::NoClipboard => "Copiar aún no está disponible en {{device}}.",
        SettingsSay::NoLicences => {
            "Las licencias de código abierto aún no se incluyen para {{device}}."
        },
        SettingsSay::NoStore => {
            "La página de la tienda aún no se puede abrir desde {{device}}. Actualiza la aplicación desde la propia tienda."
        },
        SettingsSay::Offline => {
            "No se puede acceder a la instancia desde {{device}}. Comprueba la conexión y vuelve a intentarlo."
        },
        SettingsSay::SignedOut => "No hay ninguna sesión iniciada en {{device}}.",
        SettingsSay::NotKept => {
            "La elección no se pudo guardar en {{device}}; se ha restaurado la anterior."
        },
        SettingsSay::BadAddress => {
            "Escribe la dirección de una instancia, como acme.example, para acceder a ella desde {{device}}."
        },
        SettingsSay::NoInstance => {
            "Ninguna instancia respondió a {{device}} en esa dirección. Compruébala y vuelve a intentarlo."
        },
        SettingsSay::SignOutFailed => {
            "No se pudo cerrar la sesión en {{device}}. Vuelve a intentarlo."
        },
        SettingsSay::DeviceRefused => "El sistema rechazó la solicitud en {{device}}.",
        SettingsSay::Unread => "No se pudo leer en {{device}}. Vuelve a intentarlo.",
        SettingsSay::NotSaved => "Cambio no guardado",
        SettingsSay::NotCopied => "Diagnóstico no copiado",
        SettingsSay::NotOpened => "No se pudo abrir",
        SettingsSay::NotAllowed => "Notificaciones no activadas",
        SettingsSay::Diagnostics => {
            "Versión {{version}}\nCompilación {{build}}\nNúcleo {{core}}\nInstancia {{instance}}"
        },
    }
}
