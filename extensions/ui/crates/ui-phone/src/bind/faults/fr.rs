//! What went wrong on the phone, in French.

use super::FaultWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: FaultWords) -> &'static str {
    match key {
        FaultWords::CredentialRefused => {
            "L'instance n'accepte plus cette connexion. Reconnectez-vous."
        },
        FaultWords::Forbidden => "L'instance ne vous y autorise pas.",
        FaultWords::PolicyDenied => {
            "Une règle de l'instance l'a refusé. Adressez-vous à votre administrateur."
        },
        FaultWords::NotFound => "L'instance ne l'a plus.",
        FaultWords::Limit => "Une limite de l'instance l'a refusé.",
        FaultWords::BelowMinimumVersion => {
            "Cette app est plus ancienne que ce que l'instance accepte. Mettez-la à jour."
        },
        FaultWords::Network => "L'instance est injoignable.",
        FaultWords::ProtocolStatus => "L'instance a répondu par une erreur ({{status}}).",
        FaultWords::Protocol => "L'instance a répondu d'une façon que cette app ne sait pas lire.",
        FaultWords::NoSecureStorage => {
            "Cet appareil n'a pas de stockage sécurisé où l'app peut garder la connexion."
        },
        FaultWords::SignedOut => "Vous êtes déconnecté. Reconnectez-vous.",
        FaultWords::NotOnPhone => "L'instance ne propose pas cela sur le téléphone.",
        FaultWords::AddressUnusable => {
            "Ce n'est pas une adresse. Saisissez l'adresse de l'instance, par exemple acme.systemprompt.io."
        },
        FaultWords::NotAnInstance => {
            "Aucune instance ne répond à cette adresse. Vérifiez-la et réessayez."
        },
        FaultWords::Unreachable => {
            "L'instance est injoignable. Vérifiez la connexion et réessayez."
        },
        FaultWords::Incompatible => {
            "Cette app ne peut pas se connecter à cette instance. Mettez l'app à jour."
        },
        FaultWords::Locked => {
            "Votre organisation réserve ce téléphone à {{instance}}. Connectez-vous-y."
        },
        FaultWords::OutOfStep => "La connexion s'est désynchronisée. Recommencez.",
        FaultWords::ForeignRedirect => "Le navigateur est revenu d'ailleurs. Recommencez.",
        FaultWords::SignInRefused => {
            "L'instance a refusé la connexion. Réessayez ou adressez-vous à votre administrateur."
        },
        FaultWords::CodeExpired => {
            "Ce code a expiré ou a déjà servi. Obtenez-en un nouveau et réessayez."
        },
        FaultWords::CodeRejected => "Ce code n'a jamais été émis. Vérifiez-le et réessayez.",
        FaultWords::RateLimited => "Trop de tentatives. Attendez une minute, puis réessayez.",
        FaultWords::Passkey => {
            "La connexion par clé d'accès n'a pas abouti. Utilisez plutôt le navigateur."
        },
        FaultWords::Vault => "Ce téléphone n'a pas pu garder la connexion en sécurité.",
        FaultWords::NothingKept => "Rien n'est gardé à restaurer. Connectez-vous.",
        FaultWords::CertificateRefused => {
            "Le certificat de l'instance a été refusé. Adressez-vous à votre administrateur."
        },
        FaultWords::PolicyUnsigned => {
            "La politique de l'instance ne portait pas sa signature. Adressez-vous à votre administrateur."
        },
        FaultWords::PolicyUnreadable => {
            "Cette app ne sait pas lire la politique de l'instance. Mettez l'app à jour."
        },
        FaultWords::PolicyRefused => {
            "L'instance a refusé d'envoyer sa politique. Reconnectez-vous ou adressez-vous à votre administrateur."
        },
        FaultWords::ModesUnknown => {
            "L'instance n'a pas pu dire ce que ce téléphone peut faire. Réessayez."
        },
        FaultWords::KeyNotKept => {
            "Ce téléphone n'a pas pu garder la clé de l'instance en sécurité."
        },
        FaultWords::PolicyStale => {
            "L'instance est injoignable ; la dernière politique reçue s'applique."
        },
        FaultWords::AttachmentUploading => {
            "Une pièce jointe est encore en cours d'envoi. Envoyez quand elle est prête."
        },
        FaultWords::AttachmentRefused => "Une pièce jointe a été refusée. Retirez-la pour envoyer.",
        FaultWords::AttachmentsFirstOnly => {
            "Les pièces jointes ne partent qu'avec le premier message."
        },
        FaultWords::AgentStopped => "L'agent s'est arrêté avant d'avoir fini.",
        FaultWords::AgentNotStarted => {
            "L'instance n'a pas pu démarrer l'agent dans son bac à sable."
        },
        FaultWords::AgentTimedOut => "L'agent n'a pas répondu à temps.",
        FaultWords::WroteTooMuch => "L'agent a écrit plus que la session ne le permet.",
        FaultWords::SessionError => "La session s'est arrêtée sur une erreur.",
        FaultWords::RemoteUserAtLimit => {
            "Vous avez déjà autant de sessions distantes que permis ; terminez-en une pour en démarrer une autre."
        },
        FaultWords::RemoteNodeAtLimit => {
            "L'instance exécute autant de sessions distantes qu'elle peut ; réessayez dans un instant."
        },
        FaultWords::RemoteNotRunning => "Cette session ne s'exécute plus.",
        FaultWords::RemoteOtherNode => {
            "Cette session est conservée sur un autre serveur de l'instance ; réessayez dans un instant."
        },
        FaultWords::NoReply => "La session s'est terminée sans réponse.",
        FaultWords::RunsNotOnPhone => {
            "Les exécutions ne peuvent pas être lancées depuis le téléphone."
        },
        FaultWords::RemoteNotEnabled => {
            "Les exécutions distantes ne sont pas activées sur cette instance."
        },
        FaultWords::NoSandbox => "L'instance n'a pas de bac à sable où exécuter.",
        FaultWords::RemoteOffByInstance => "L'instance a désactivé les exécutions distantes.",
        FaultWords::RemoteOffByAdmin => {
            "Votre administrateur a désactivé les exécutions distantes."
        },
        FaultWords::RunStarted => "L'exécution a démarré.",
        FaultWords::DictationUnavailable => "La dictée n'est pas disponible sur ce téléphone.",
        FaultWords::DictationNoMic => {
            "La dictée a besoin du micro. Autorisez-le dans les réglages du téléphone."
        },
        FaultWords::PushTokenUnusable => {
            "Le téléphone a donné un jeton de notification que l'app ne peut pas utiliser."
        },
    }
}
