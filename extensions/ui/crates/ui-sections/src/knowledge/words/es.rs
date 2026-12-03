//! What the knowledge section says in Spanish.

use super::KnowledgeSay;

#[must_use]
pub(super) const fn text(key: KnowledgeSay) -> &'static str {
    match key {
        KnowledgeSay::WithheldHere => "Este teléfono aún no ofrece {{what}}.",
        KnowledgeSay::CanRead => "leer la base de conocimiento",
        KnowledgeSay::CanChange => "cambiar la base de conocimiento",
        KnowledgeSay::SignIn => "Inicia sesión de nuevo para leer la base de conocimiento.",
        KnowledgeSay::Forbidden => "Esta cuenta no puede hacer eso en la instancia.",
        KnowledgeSay::NotFound => "La instancia no lo tiene.",
        KnowledgeSay::Conflict => {
            "La página cambió antes de que llegara tu guardado. Ábrela de nuevo y repite el cambio."
        },
        KnowledgeSay::Taken => "Ya hay una página con ese nombre.",
        KnowledgeSay::Invalid => "La instancia rechazó lo enviado.",
        KnowledgeSay::SearchOff => "La búsqueda no está configurada en esta instancia.",
        KnowledgeSay::Unreachable => "No se puede contactar con la instancia.",
        KnowledgeSay::Unexpected => "No se pudo leer la respuesta de la instancia.",
        KnowledgeSay::DidCreate => "Página añadida.",
        KnowledgeSay::DidSave => "Página guardada.",
        KnowledgeSay::DidBin => "Página movida a la papelera.",
    }
}
