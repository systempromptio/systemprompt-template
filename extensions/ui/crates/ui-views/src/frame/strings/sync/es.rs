//! The sync line's words in Spanish.

use super::SyncWords;

#[must_use]
pub(super) const fn text(key: SyncWords) -> &'static str {
    match key {
        SyncWords::AgoNow => "ahora mismo",
        SyncWords::AgoMinutes => "hace {{count}} min",
        SyncWords::AgoHours => "hace {{count}} h",
        SyncWords::AgoDays => "hace {{count}} d",
        SyncWords::CauseUnreachable => "la instancia no está accesible",
        SyncWords::CauseRateLimited => "la instancia está limitando las solicitudes",
        SyncWords::CauseRefused => "la instancia rechazó el inicio de sesión",
        SyncWords::CauseKeyChanged => "la clave de la instancia cambió",
        SyncWords::CauseBadSignature => "una firma no se pudo verificar",
        SyncWords::CauseStale => "la instancia envió datos obsoletos",
        SyncWords::CauseInvalid => "la instancia envió datos que no se pudieron interpretar",
        SyncWords::CauseInsecure => "la conexión no es segura",
        SyncWords::CauseService => "la instancia tuvo un error",
        SyncWords::CauseNoHost => "la instancia no ofrece la aplicación de escritorio",
        SyncWords::CauseNotEnabled => {
            "la aplicación de escritorio no está activada para esta cuenta"
        },
        SyncWords::OfflineSinceCause => "Sin conexión desde {{ago}}: {{cause}}",
        SyncWords::FailedCause => "La sincronización falló {{ago}}: {{cause}}",
        SyncWords::Inactive => "No es la instancia activa",
        SyncWords::NoSync => "Aún sin sincronizar",
        SyncWords::Waiting => "Esperando para sincronizar",
        SyncWords::Syncing => "Sincronizando",
        SyncWords::Synced => "Sincronizado {{ago}}",
        SyncWords::OfflineSince => "Sin conexión desde {{ago}}",
        SyncWords::SyncFailed => "La sincronización falló {{ago}}",
        SyncWords::FixRetry => "Reintentar",
        SyncWords::FixSignIn => "Iniciar sesión",
        SyncWords::FixReviewKey => "Revisar la clave",
        SyncWords::FixDetails => "Detalles",
        SyncWords::InstanceWithHost => "{{label}} ({{host}})",
    }
}
