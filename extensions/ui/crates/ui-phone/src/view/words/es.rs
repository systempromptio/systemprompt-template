//! The shell's words in Spanish.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "Nuevo chat",
        ShellWords::ChatNotOffered => "El chat no se ofrece en esta instancia.",
        ShellWords::NoAgent => "Todavía no hay ningún agente con el que hablar.",
        ShellWords::Message => "Mensaje",
        ShellWords::Ask => "Pregunta lo que quieras",
        ShellWords::Listening => "Escuchando",
        ShellWords::Search => "Buscar",
        ShellWords::SearchSessions => "Buscar sesiones",
        ShellWords::Sessions => "Sesiones",
        ShellWords::Today => "Hoy",
        ShellWords::Yesterday => "Ayer",
        ShellWords::Earlier => "Anteriores",
        ShellWords::Recent => "Recientes",
        ShellWords::NoSessions => "Todavía no hay sesiones.",
        ShellWords::NoMatches => "Ninguna sesión coincide.",
        ShellWords::Settings => "Ajustes",
        ShellWords::SignedIn => "Sesión iniciada",
        ShellWords::Synced => "Sincronizado",
        ShellWords::Reconnecting => "Reconectando",
        ShellWords::Offline => "Sin conexión",
        ShellWords::NotSynced => "Sin sincronizar",
        ShellWords::Hello => "Hola",
        ShellWords::Starting => "Iniciando",
        ShellWords::NeedsYou => "Te necesitan",
        ShellWords::Waiting => "{{count}} en espera",
        ShellWords::Notices => "Avisos",
        ShellWords::Inbox => "Bandeja de entrada",
        ShellWords::Notification => "Notificación",
        ShellWords::Request => "Solicitud",
    }
}
