//! The working pane's words in Spanish.

use super::ArtifactWords;

#[must_use]
pub(super) const fn text(key: ArtifactWords) -> &'static str {
    match key {
        ArtifactWords::Pane => "Panel de trabajo",
        ArtifactWords::Submit => "Enviar",
        ArtifactWords::Required => "Rellena este campo.",
        ArtifactWords::NotANumber => "Introduce un número, como 42 o 3,5.",
        ArtifactWords::CopyTable => "Copiar tabla",
        ArtifactWords::EmptyTable => "Todavía no hay filas.",
        ArtifactWords::EmptyList => "Todavía no hay elementos.",
        ArtifactWords::EmptyChart => "Todavía no hay valores que representar.",
        ArtifactWords::EmptyText => "Todavía no hay texto.",
        ArtifactWords::Done => "hecho",
        ArtifactWords::NotDone => "pendiente",
        ArtifactWords::Yes => "Sí",
        ArtifactWords::No => "No",
        ArtifactWords::KindText => "Documento",
        ArtifactWords::KindTable => "Tabla",
        ArtifactWords::KindList => "Lista",
        ArtifactWords::KindChart => "Gráfico",
        ArtifactWords::KindForm => "Formulario",
        ArtifactWords::Version => "Versión {{n}}",
        ArtifactWords::RowOne => "{{count}} fila",
        ArtifactWords::RowOther => "{{count}} filas",
        ArtifactWords::CmdSubmit => "Enviar el formulario",
        ArtifactWords::CmdCopyTable => "Copiar la tabla",
    }
}
