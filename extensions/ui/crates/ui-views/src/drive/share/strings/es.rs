//! The share panel's words in Spanish.

use super::ShareWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Share => "Compartir",
        W::ShareTitle => "Compartir {{name}}",
        W::Invite => "Invitar por nombre o correo",
        W::InviteSend => "Invitar",
        W::People => "Personas con acceso",
        W::Loading => "Cargando quién tiene acceso",
        W::You => "Tú",
        W::Owner => "Propietario",
        W::LevelView => "Ver",
        W::LevelComment => "Comentar",
        W::LevelEdit => "Editar",
        W::LevelShare => "Compartir",
        W::LevelOf => "Acceso de {{name}}",
        W::Remove => "Quitar el acceso",
        W::MakeOwner => "Hacer propietario",
        W::FromFolder => "De la carpeta {{folder}}",
        W::ReasonYou => "Lo que cambies aquí se hace en tu nombre.",
        W::ReasonSignIn => {
            "Inicia sesión para actuar en tu nombre y cambiar quién tiene acceso, o cámbialo en Governance."
        },
        W::ReasonLevel => {
            "Tu acceso ({{level}}) no te permite compartir este documento: su propietario sí puede."
        },
        W::ReasonGovernance => {
            "Cambia quién tiene acceso en Governance: solo tú puedes compartir este documento."
        },
        W::SignIn => "Iniciar sesión",
        W::Governance => "Abrir en Governance",
        W::CopyLink => "Copiar enlace",
        W::Cancel => "Cancelar",
        W::LinksTitle => "Enlace público",
        W::LinksHint => "Cualquiera con el enlace puede leer este documento sin iniciar sesión.",
        W::LinksExpiry => "El enlace caduca",
        W::LinksCreate => "Crear enlace",
        W::LinksNew => "Nuevo enlace público",
        W::LinksOnce => "Cópialo ahora: no se volverá a mostrar.",
        W::LinksCopy => "Copiar el enlace público",
        W::LinksHide => "Hecho",
        W::LinksNone => "No hay enlaces públicos activos",
        W::LinksExpires => "Caduca el {{date}}",
        W::LinksNever => "Aún no se ha abierto",
        W::LinksOpens => "Abierto {{count}} veces, la última {{when}}",
        W::LinksProtected => "Contraseña",
        W::LinksRevoke => "Revocar",
        W::LinksConfirm => "Revocar el enlace",
        W::InvitesTitle => "Invitaciones",
        W::InvitesNone => "No hay invitaciones pendientes",
        W::InvitesPending => "Pendiente",
        W::InvitesClaimed => "Aceptada",
        W::InvitesExpires => "{{level}}, caduca el {{date}}",
        W::InvitesRevoke => "Revocar",
        W::InvitesConfirm => "Revocar la invitación",
        W::TransferTitle => "Transferir {{name}}",
        W::TransferText => "{{person}} será su propietario. Conservas el acceso de edición.",
        W::TransferConfirm => "Transferir a {{person}}",
        W::CardGrantTitle => "¿Permitir que el agente comparta?",
        W::CardTransferTitle => "¿Permitir que el agente ceda la propiedad?",
        W::CardRevokeTitle => "¿Permitir que el agente quite el acceso?",
        W::CardGrant => "Compartir {{target}} con {{subject}}, {{level}}",
        W::CardTransfer => {
            "Hacer a {{subject}} propietario de {{target}}. El propietario actual conserva el acceso de edición."
        },
        W::CardRevoke => "Quitar el acceso de todos a {{target}}: solo su propietario lo conserva.",
        W::CardNote => "Nota: {{note}}",
        W::CardAsYou => "Si lo permites, se hace en tu nombre.",
        W::CardApprove => "Permitir",
        W::CardDeny => "Rechazar",
        W::CardRole => "Rol: {{level}}",
        W::CardRoleMenu => "Cambiar el rol",
        W::CardReason => "Por qué lo rechazas",
        W::CardReasonHint => "Dile al agente qué hacer en su lugar",
        W::CardSendDeny => "Rechazar con el motivo",
        W::CardEnded => "Tu sesión ha caducado. Vuelve a iniciar sesión y se hará en tu nombre.",
        W::CardSignIn => "Volver a iniciar sesión",
        W::CardMissing => "sin indicar",
        W::CmdOpen => "Compartir este documento",
        W::CmdClose => "Cerrar el panel de compartir",
        W::CmdInvite => "Invitar a las personas nombradas",
        W::CmdRoles => "Cambiar el acceso de esta persona",
        W::CmdSetRole => "Dejar que esta persona solo vea",
        W::CmdRemove => "Quitar el acceso de esta persona",
        W::CmdTransfer => "Hacer propietaria a esta persona",
        W::CmdConfirmTransfer => "Transferir la propiedad",
        W::CmdCancelTransfer => "Conservar la propiedad",
        W::CmdCreateLink => "Crear un enlace público",
        W::CmdCopyNewLink => "Copiar el nuevo enlace público",
        W::CmdHideNewLink => "Ocultar el nuevo enlace público",
        W::CmdAskRevokeLink => "Revocar este enlace público",
        W::CmdRevokeLink => "Confirmar la revocación del enlace",
        W::CmdAskRevokeInvite => "Revocar esta invitación",
        W::CmdRevokeInvite => "Confirmar la revocación de la invitación",
        W::CmdCancelRevoke => "Conservarlo",
        W::CmdCopyDocument => "Copiar el enlace del documento",
        W::CmdSignIn => "Iniciar sesión para compartir en tu nombre",
        W::CmdGovernance => "Abrir el panel de compartir en Governance",
        W::CmdCardApprove => "Permitir lo que comparte el agente",
        W::CmdCardRole => "Cambiar el rol que pide el agente",
        W::CmdCardReason => "Rechazar lo que comparte el agente con un motivo",
        W::CmdCardDeny => "Rechazar lo que comparte el agente",
        W::CmdCardCancel => "Guardar el motivo",
        W::CmdCardSignIn => "Volver a iniciar sesión para permitirlo",
    }
}
