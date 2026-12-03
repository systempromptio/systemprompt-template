//! What the Governance cards say in Spanish.

use super::CardWords;

#[must_use]
pub(super) const fn text(key: CardWords) -> &'static str {
    match key {
        CardWords::Filter => "Mostrar",
        CardWords::FilterAll => "Todas las decisiones",
        CardWords::FilterAllowed => "Permitidas",
        CardWords::FilterDenied => "Denegadas",
        CardWords::FilterTitle => "Mostrar decisiones",
        CardWords::Today => "Hoy",
        CardWords::Yesterday => "Ayer",
        CardWords::Earlier => "Antes",
        CardWords::Allowed => "Permitida",
        CardWords::Warned => "Con aviso",
        CardWords::Asked => "Consultada",
        CardWords::Denied => "Denegada",
        CardWords::Pending => "En espera",
        CardWords::Loading => "Cargando decisiones",
        CardWords::EmptyTitle => "Aún no hay decisiones.",
        CardWords::EmptyNext => {
            "Cada llamada a una herramienta de tus agentes aparece aquí con lo que decidió la instancia."
        },
        CardWords::NoMatch => "Ninguna decisión coincide.",
        CardWords::Unavailable => "Gobernanza no disponible",
        CardWords::NotHere => "No disponible aquí",
        CardWords::Retry => "Reintentar",
        CardWords::Refresh => "Actualizar",
        CardWords::More => "Mostrar decisiones anteriores",
        CardWords::StaleSince => "Mostrado desde {{when}}. {{cause}}",
        CardWords::NotDone => "No se pudo completar. {{cause}}",
        CardWords::FactOutcome => "Resultado",
        CardWords::FactTool => "Herramienta",
        CardWords::FactSubject => "Actuó sobre",
        CardWords::FactPolicy => "Política",
        CardWords::FactReason => "Motivo",
        CardWords::FactSource => "Definida por",
        CardWords::FactWhen => "Cuándo",
        CardWords::FactSession => "Sesión",
        CardWords::FactTrace => "Traza",
        CardWords::Gone => "Esta decisión ya no aparece en la lista.",
        CardWords::RowSaid => "{{outcome}}: {{call}}, {{when}}",
        CardWords::Decisions => "Decisiones",
    }
}
