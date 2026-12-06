//! What the Drive section says in Spanish.

use super::DriveSay;

#[must_use]
pub(super) const fn text(key: DriveSay) -> &'static str {
    match key {
        DriveSay::NotChanged => "El cambio no se hizo",
        DriveSay::NotUploaded => "El archivo no se subió",
        DriveSay::NotOpened => "No se pudo abrir",
        DriveSay::NotShared => "El uso compartido no cambió",
        DriveSay::NotCommented => "El comentario no se publicó",
        DriveSay::NotRestored => "La revisión no se restauró",
        DriveSay::NotDownloaded => "El archivo no se descargó",
        DriveSay::Unreachable => {
            "Ninguna instancia tiene sesión para llegar a Drive. Inicia sesión de nuevo y reintenta."
        },
        DriveSay::NameEmpty => "Ponle un nombre.",
        DriveSay::NameSeparator => {
            "Un nombre no puede llevar una barra. Quítala y guarda de nuevo."
        },
        DriveSay::IntoItself => {
            "Una carpeta no puede moverse dentro de sí misma. Elige otra carpeta."
        },
        DriveSay::NotText => "Este archivo no es texto que esta app pueda mostrar.",
        DriveSay::FileUnread => "No se pudo leer el archivo elegido. Elígelo de nuevo.",
        DriveSay::NotSaved => "No se pudo escribir el archivo ahí. Elige otro lugar.",
        DriveSay::MissingFile => {
            "El contenido de este archivo falta en la instancia. Un administrador debe restaurarlo."
        },
        DriveSay::CopyOf => "Copia de {{name}}",
        DriveSay::WithheldHere => "{{what}} aún no está disponible en este dispositivo.",
        DriveSay::CanUpload => "Subir un archivo",
        DriveSay::CanPageView => "La vista de página de un documento de oficina",
        DriveSay::CanNewDocument => "Crear un documento",
        DriveSay::CanClipboard => "Copiar al portapapeles",
        DriveSay::CanSharing => "Compartir",
        DriveSay::CanRevisions => "El historial de revisiones",
        DriveSay::CanComments => "Los comentarios",
        DriveSay::CanDownload => "Descargar un archivo",
        DriveSay::FactAccess => "Acceso",
        DriveSay::FactFolder => "Carpeta",
        DriveSay::FactUpdated => "Actualizado",
        DriveSay::FactComments => "Comentarios",
        DriveSay::CommentsCount => "{{open}} abiertos, {{resolved}} resueltos",
        DriveSay::LevelView => "Puede ver",
        DriveSay::LevelComment => "Puede comentar",
        DriveSay::LevelEdit => "Puede editar",
        DriveSay::LevelShare => "Puede compartir",
        DriveSay::LevelOwn => "Propietario",
    }
}
