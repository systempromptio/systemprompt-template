//! A session's edits' words in Spanish.

use super::EditWords;

#[must_use]
pub(super) const fn text(key: EditWords) -> &'static str {
    match key {
        EditWords::Changes => "Cambios",
        EditWords::ChangedFiles => "Archivos modificados",
        EditWords::NoChanges => "Sin cambios en archivos",
        EditWords::Back => "Atrás",
        EditWords::Diff => "Diferencias",
        EditWords::Binary => "Un archivo binario; sus cambios no se muestran",
        EditWords::NoLines => "Sin cambios de líneas",
        EditWords::RevertTitle => "Volver a antes de este mensaje",
        EditWords::RevertBody => {
            "Este mensaje y todos los posteriores se ocultan, y se deshacen los cambios de archivos que hicieron. Restaurar los recupera hasta que se envíe el siguiente mensaje."
        },
        EditWords::Revert => "Revertir",
        EditWords::Reverted => {
            "Se volvió a un mensaje anterior. Enviar un mensaje lo hace definitivo."
        },
        EditWords::Restore => "Restaurar",
        EditWords::MenuRename => "Cambiar nombre",
        EditWords::RenameTitle => "Cambiar el nombre de la sesión",
        EditWords::RenameField => "Nombre",
        EditWords::Save => "Guardar",
        EditWords::CmdSignOut => "Cerrar sesión",
        EditWords::CmdCloseOtherTabs => "Cerrar las demás pestañas",
        EditWords::CmdSessionAction => "Usar la opción seleccionada del menú de la sesión",
        EditWords::CmdConfirmDelete => "Eliminar la sesión",
        EditWords::CmdCancelDelete => "Conservar la sesión",
        EditWords::CmdOpenChange => "Abrir el archivo modificado seleccionado",
        EditWords::CmdCloseChange => "Volver a los archivos modificados",
        EditWords::CmdExpandFold => "Mostrar las líneas sin cambios seleccionadas",
        EditWords::CmdConfirmRevert => "Volver al mensaje",
        EditWords::CmdCancelRevert => "Conservar la conversación",
        EditWords::CmdUnrevert => "Restaurar los mensajes revertidos",
        EditWords::CmdConfirmRename => "Guardar el nombre nuevo",
        EditWords::CmdCancelRename => "Conservar el nombre anterior",
        EditWords::ChangedFile => "{{path}}, {{added}} añadidas, {{removed}} eliminadas",
        EditWords::ShowUnchangedOne => "Mostrar {{count}} línea sin cambios",
        EditWords::ShowUnchangedOther => "Mostrar {{count}} líneas sin cambios",
        EditWords::Cut => "Se muestran las primeras {{shown}} líneas de estas diferencias",
        EditWords::LineAdded => "Añadida",
        EditWords::LineRemoved => "Eliminada",
        EditWords::LineContext => "Sin cambios",
        EditWords::NoNewline => "Sin salto de línea al final del archivo",
        EditWords::LineText => "{{what}}: {{text}}",
        EditWords::LineNumbered => "{{what}}, línea {{line}}: {{text}}",
    }
}
