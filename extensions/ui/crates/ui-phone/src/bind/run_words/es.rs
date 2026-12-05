//! A run's words in Spanish.

use super::RunWords;

#[must_use]
pub(super) const fn text(key: RunWords) -> &'static str {
    match key {
        RunWords::Running => "En curso",
        RunWords::WaitingApproval => "Esperando aprobación",
        RunWords::Idle => "Inactiva",
        RunWords::Offline => "Sin conexión",
        RunWords::Completed => "Completada",
        RunWords::Failed => "Fallida",
        RunWords::Cancelled => "Cancelada",
        RunWords::Released => "En pausa hasta tu próximo mensaje",
        RunWords::ModeLocal => "Local",
        RunWords::ModeSandboxed => "Aislada",
        RunWords::ModeRemote => "Remota",
        RunWords::Started => "Iniciada",
        RunWords::Finished => "Terminada",
        RunWords::Error => "Error",
        RunWords::Step => "Paso",
        RunWords::Message => "Mensaje",
        RunWords::Tool => "Herramienta",
        RunWords::State => "Estado",
        RunWords::Event => "Evento",
    }
}
