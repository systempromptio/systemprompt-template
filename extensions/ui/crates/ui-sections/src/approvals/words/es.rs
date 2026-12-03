//! What the Approvals section says in Spanish.

use super::ApprovalsSay;

#[must_use]
pub(super) const fn text(key: ApprovalsSay) -> &'static str {
    match key {
        ApprovalsSay::WithheldHere => "{{what}} aún no está disponible en este dispositivo.",
        ApprovalsSay::CanQueue => "Leer las aprobaciones",
        ApprovalsSay::CanDetail => "Abrir una solicitud",
        ApprovalsSay::CanLasting => "Permitir más allá de esta llamada",
        ApprovalsSay::CanReason => "Denegar con un motivo",
        ApprovalsSay::Lapsed => "Esta solicitud ya fue respondida o ha caducado.",
        ApprovalsSay::Unreachable => "No se puede contactar con la instancia.",
        ApprovalsSay::Gone => "Esta solicitud ya no está en espera.",
    }
}
