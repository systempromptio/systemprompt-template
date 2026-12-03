//! The working pane's words in Spanish.

use super::WorkWords;

#[must_use]
pub(super) const fn text(key: WorkWords) -> &'static str {
    match key {
        WorkWords::WorkPane => "Panel de trabajo",
        WorkWords::Back => "Atrás",
        WorkWords::Forward => "Adelante",
        WorkWords::ClosePane => "Cerrar el panel de trabajo",
        WorkWords::AskAbout => "Preguntar sobre esto",
        WorkWords::OpenInPane => "Abrir en el panel de trabajo",
        WorkWords::Empty => {
            "Abre un documento, un dato, una decisión o un cambio y aparecerá aquí junto a la conversación."
        },
        WorkWords::EmptyTitle => "Nada abierto aquí",
        WorkWords::WorkingOn => "Trabajando en",
        WorkWords::ShowInPane => "Lo muestra en el panel de trabajo",
        WorkWords::BackToConversation => "Volver a la conversación",
        WorkWords::ShowSidebar => "Mostrar la barra lateral",
        WorkWords::HideSidebar => "Ocultar la barra lateral",
        WorkWords::ShowPane => "Mostrar el panel de trabajo",
        WorkWords::HidePane => "Ocultar el panel de trabajo",
        WorkWords::ResizeSidebar => "Cambiar el tamaño de la barra lateral",
        WorkWords::ResizePane => "Cambiar el tamaño del panel de trabajo",
        WorkWords::CmdTogglePane => "Visibilidad del panel de trabajo",
        WorkWords::CmdBack => "Atrás en el panel de trabajo",
        WorkWords::CmdForward => "Adelante en el panel de trabajo",
        WorkWords::CmdClearBinding => "Dejar de trabajar en el tema",
        WorkWords::Inbox => "Bandeja de entrada",
        WorkWords::Drive => "Drive",
        WorkWords::Brain => "Brain",
        WorkWords::Governance => "Gobernanza",
        WorkWords::Messages => "Mensajes",
        WorkWords::Members => "Miembros",
        WorkWords::SessionDetails => "Detalles de la sesión",
        WorkWords::Chat => "Chat",
        WorkWords::Proposals => "Cambios propuestos",
        WorkWords::Reload => "Recargar",
        WorkWords::ChangedLines => "Líneas modificadas",
        WorkWords::OpenNamed => "Abrir {{name}}",
        WorkWords::WorkingOnTitle => "Trabajando en {{title}}",
        WorkWords::StopWorkingOn => "Dejar de trabajar en {{title}}",
        WorkWords::ProposedOne => "{{count}} cambio propuesto",
        WorkWords::ProposedOther => "{{count}} cambios propuestos",
        WorkWords::AuthorAgent => "{{name}} (agente), {{opened}}",
        WorkWords::Author => "{{name}}, {{opened}}",
        WorkWords::ChangeFrom => "Cambio propuesto por {{name}}",
        WorkWords::Inserted => "Añadido: {{text}}",
        WorkWords::Deleted => "Eliminado: {{text}}",
        WorkWords::Unchanged => "Sin cambios: {{text}}",
    }
}
