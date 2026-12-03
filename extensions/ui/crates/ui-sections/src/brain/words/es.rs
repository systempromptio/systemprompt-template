//! What the Brain section says in Spanish.

use super::BrainSay;

#[must_use]
pub(super) const fn text(key: BrainSay) -> &'static str {
    match key {
        BrainSay::Disabled => "El cerebro no está activado en esta instancia.",
        BrainSay::SignIn => "Inicia sesión de nuevo para leer el cerebro.",
        BrainSay::Forbidden => "Esta cuenta no puede hacer eso en la instancia.",
        BrainSay::NotFound => "La instancia ya no lo conserva.",
        BrainSay::Erased => "Este hecho fue borrado.",
        BrainSay::Conflict => {
            "El hecho cambió antes de que esto llegara. Léelo de nuevo y reinténtalo."
        },
        BrainSay::Invalid => "La instancia rechazó lo enviado.",
        BrainSay::Limit => "La instancia pidió a este dispositivo esperar antes de reintentarlo.",
        BrainSay::Unreachable => "No se puede contactar con la instancia.",
        BrainSay::Unexpected => "No se pudo leer la respuesta de la instancia.",
        BrainSay::WithheldHere => "{{what}} aún no está disponible en este dispositivo.",
        BrainSay::CanFacts => "Leer hechos",
        BrainSay::CanProposals => "Leer propuestas",
        BrainSay::CanChanges => "Cambiar hechos",
        BrainSay::DidConfirm => "Hecho confirmado.",
        BrainSay::DidDispute => "Disputa registrada.",
        BrainSay::DidRetract => "Hecho retirado.",
        BrainSay::DidPin => "Hecho fijado.",
        BrainSay::DidUnpin => "Hecho desfijado.",
        BrainSay::DidEnter => "Enviado. El hecho aparece cuando la instancia lo haya incorporado.",
        BrainSay::DidEdit => "Campos guardados.",
        BrainSay::DidErase => "Hecho borrado.",
        BrainSay::DidApprove => "Propuesta aprobada.",
        BrainSay::DidReject => "Propuesta rechazada.",
        BrainSay::NeedKind => "Indica el tipo de hecho.",
        BrainSay::NeedSubject => "Escribe el sujeto como tipo:nombre, por ejemplo client:acme.",
        BrainSay::NeedFields => "Añade al menos un campo.",
        BrainSay::BadField => "La línea {{line}} no está escrita como nombre: valor.",
        BrainSay::NeedReason => "Di por qué disputas este hecho.",
    }
}
