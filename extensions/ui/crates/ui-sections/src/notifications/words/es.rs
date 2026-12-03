//! What the Notifications section says in Spanish.

use super::NoticesSay;

#[must_use]
pub(super) const fn text(key: NoticesSay) -> &'static str {
    match key {
        NoticesSay::NotServed => "Esta instancia no tiene canal de notificaciones.",
        NoticesSay::Disabled => "Las notificaciones no están activadas para este dispositivo.",
        NoticesSay::Unreachable => "No se puede contactar con la instancia.",
        NoticesSay::RateLimited => {
            "La instancia pidió a este dispositivo que espere antes de volver a leer."
        },
        NoticesSay::Declined => "La instancia se negó a compartir tus notificaciones.",
        NoticesSay::HostWithheld => "La instancia no atiende a esta aplicación.",
        NoticesSay::Unreadable => "No se pudo leer la respuesta de la instancia.",
        NoticesSay::Gone => "Esta notificación ya no está en la instancia.",
        NoticesSay::Elsewhere => "una página de la instancia",
        NoticesSay::WithheldHere => "{{what}} aún no está disponible en este dispositivo.",
        NoticesSay::CanFeed => "Leer las notificaciones",
        NoticesSay::CanOlder => "Leer las notificaciones anteriores",
        NoticesSay::CanAccess => "Pedir acceso",
        NoticesSay::CanPush => "Las notificaciones push",
        NoticesSay::CanPushSettings => "Abrir los ajustes de notificaciones",
    }
}
