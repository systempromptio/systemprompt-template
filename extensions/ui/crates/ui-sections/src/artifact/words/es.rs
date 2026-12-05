//! What the Artifacts section says in Spanish.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Ampliar",
        ArtifactSay::Collapse => "Contraer",
        ArtifactSay::OpenInPane => "Abrir en el panel",
        ArtifactSay::Copy => "Copiar tabla",
        ArtifactSay::Copied => "Copiado",
        ArtifactSay::Filter => "Filtrar filas",
        ArtifactSay::ClearFilter => "Borrar filtro",
        ArtifactSay::NoMatch => "Ninguna fila coincide con el filtro.",
        ArtifactSay::SortedAsc => "Orden ascendente",
        ArtifactSay::SortedDesc => "Orden descendente",
        ArtifactSay::Submit => "Enviar",
        ArtifactSay::Sending => "Enviando",
        ArtifactSay::Sent => "Enviado",
        ArtifactSay::NotSent => "No se envió. Inténtalo de nuevo.",
        ArtifactSay::Stale => {
            "Este formulario tiene una versión más reciente. Revísalo y vuelve a enviarlo."
        },
        ArtifactSay::Withheld => "Aún no está disponible en este dispositivo.",
        ArtifactSay::Unreadable => "No se pudo leer el artefacto.",
        ArtifactSay::Retry => "Reintentar",
        ArtifactSay::Required => "Obligatorio",
        ArtifactSay::KindText => "Texto",
        ArtifactSay::KindTable => "Tabla",
        ArtifactSay::KindList => "Lista",
        ArtifactSay::KindChart => "Gráfico",
        ArtifactSay::KindForm => "Formulario",
        ArtifactSay::Version => "Versión {{n}}",
        ArtifactSay::Count => "{{n}} artefactos",
        ArtifactSay::CountOne => "1 artefacto",
        ArtifactSay::ListTitle => "Artefactos de este chat",
        ArtifactSay::Empty => "Aún no hay artefactos en este chat.",
        ArtifactSay::Loading => "Cargando",
        ArtifactSay::More => "Más",
    }
}
