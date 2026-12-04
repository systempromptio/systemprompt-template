//! The routine form's words in French.

use super::RoutineFormWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RoutineFormWords) -> &'static str {
    match key {
        RoutineFormWords::TitleCreate => "Nouvelle routine",
        RoutineFormWords::TitleEdit => "Modifier la routine",
        RoutineFormWords::Description => {
            "Le même formulaire où que la routine s'exécute : seul l'endroit change."
        },
        RoutineFormWords::Name => "Nom",
        RoutineFormWords::NamePlaceholder => "Résumé hebdomadaire des tickets",
        RoutineFormWords::Prompt => "Instructions",
        RoutineFormWords::PromptPlaceholder => {
            "Dites à l'agent quoi faire, et ce qu'il ne doit pas toucher."
        },
        RoutineFormWords::Agent => "Agent",
        RoutineFormWords::AgentDefault => "Agent par défaut",
        RoutineFormWords::Model => "Modèle",
        RoutineFormWords::ModelDefault => "Modèle par défaut",
        RoutineFormWords::When => "Quand elle s'exécute",
        RoutineFormWords::TriggerManual => "Seulement quand je la lance",
        RoutineFormWords::TriggerDaily => "Tous les jours",
        RoutineFormWords::TriggerWeekdays => "Jours ouvrés",
        RoutineFormWords::TriggerWeekly => "Chaque semaine",
        RoutineFormWords::TriggerMonthly => "Chaque mois",
        RoutineFormWords::TriggerInterval => "Toutes les quelques minutes ou heures",
        RoutineFormWords::TriggerCron => "Cron personnalisé",
        RoutineFormWords::TriggerOnce => "Une fois",
        RoutineFormWords::Time => "Heure",
        RoutineFormWords::TimeHint => "Horloge sur 24 heures, comme 09:07.",
        RoutineFormWords::Days => "Jours",
        RoutineFormWords::Sunday => "Dimanche",
        RoutineFormWords::Monday => "Lundi",
        RoutineFormWords::Tuesday => "Mardi",
        RoutineFormWords::Wednesday => "Mercredi",
        RoutineFormWords::Thursday => "Jeudi",
        RoutineFormWords::Friday => "Vendredi",
        RoutineFormWords::Saturday => "Samedi",
        RoutineFormWords::Day => "Jour du mois",
        RoutineFormWords::Every => "Toutes les",
        RoutineFormWords::Minutes => "Minutes",
        RoutineFormWords::Hours => "Heures",
        RoutineFormWords::Cron => "Cron",
        RoutineFormWords::CronHint => {
            "Cinq champs : minute, heure, jour, mois, jour de la semaine."
        },
        RoutineFormWords::CronEquivalent => "Cron : {{cron}}",
        RoutineFormWords::Zone => "Fuseau horaire",
        RoutineFormWords::OnceAt => "S'exécute le",
        RoutineFormWords::Next => "Prochaines exécutions",
        RoutineFormWords::NextNone => "Rien à prévisualiser pour l'instant.",
        RoutineFormWords::NextAt => "{{date}} à {{time}}",
        RoutineFormWords::Late => {
            "Les exécutions à l'heure pile peuvent démarrer un peu en retard quand beaucoup de planifications coïncident."
        },
        RoutineFormWords::Where => "Où elle s'exécute",
        RoutineFormWords::Local => "Cet ordinateur",
        RoutineFormWords::LocalText => {
            "Avec vos dossiers, compétences et connecteurs. Seulement tant que l'application est ouverte."
        },
        RoutineFormWords::Cloud => "Cloud",
        RoutineFormWords::CloudText => {
            "S'exécute dans le cloud, même quand cet ordinateur est éteint."
        },
        RoutineFormWords::CloudChecking => "Vérification que le cloud peut l'exécuter.",
        RoutineFormWords::CloudUnavailable => "Le cloud ne peut pas l'exécuter : {{reason}}",
        RoutineFormWords::Inputs => "Entrées",
        RoutineFormWords::Outputs => "Sorties",
        RoutineFormWords::Credentials => "Identifiants",
        RoutineFormWords::CredentialsEmpty => {
            "Vous n'avez pas encore d'identifiants. Ajoutez-en un dans Identifiants."
        },
        RoutineFormWords::CredentialExpired => "Expiré",
        RoutineFormWords::CredentialMissing => "Manquant",
        RoutineFormWords::ManageCredentials => "Gérer les identifiants",
        RoutineFormWords::Active => "Active",
        RoutineFormWords::ActiveHint => {
            "Désactivez-la pour enregistrer la routine sans l'exécuter."
        },
        RoutineFormWords::Attention => "Certains champs demandent votre attention.",
        RoutineFormWords::Cancel => "Annuler",
        RoutineFormWords::Back => "Planifiées",
        RoutineFormWords::Save => "Enregistrer la routine",
        RoutineFormWords::Saving => "Enregistrement",
        RoutineFormWords::Dirty => "Modifications non enregistrées",
        RoutineFormWords::DiscardTitle => "Abandonner les modifications ?",
        RoutineFormWords::DiscardText => "Ce que vous avez modifié dans cette routine sera perdu.",
        RoutineFormWords::DiscardConfirm => "Abandonner",
        RoutineFormWords::DiscardKeep => "Continuer à modifier",
        RoutineFormWords::Loading => "Lecture des agents, modèles et identifiants.",
        RoutineFormWords::Offline => {
            "Vous êtes hors ligne. Vos modifications restent ici jusqu'à votre retour."
        },
        RoutineFormWords::Refused => "Non autorisé : {{reason}}",
        RoutineFormWords::Failed => "Le formulaire n'a pas pu être lu : {{cause}}",
        RoutineFormWords::Retry => "Réessayer",
        RoutineFormWords::SaveFailed => "Non enregistrée : {{cause}}",
        RoutineFormWords::ErrName => "Un nom est requis.",
        RoutineFormWords::ErrPrompt => "Écrivez les instructions.",
        RoutineFormWords::ErrAgent => "Un agent est requis.",
        RoutineFormWords::ErrTime => "Choisissez une heure.",
        RoutineFormWords::ErrDays => "Choisissez au moins un jour.",
        RoutineFormWords::ErrDay => "Choisissez un jour de 1 à 31.",
        RoutineFormWords::ErrCronEmpty => "Écrivez un cron : cinq champs, la minute d'abord.",
        RoutineFormWords::ErrCronCount => {
            "Un cron a cinq champs : minute, heure, jour, mois, jour de la semaine."
        },
        RoutineFormWords::ErrCronMinute => "La minute doit être entre 0 et 59.",
        RoutineFormWords::ErrCronHour => "L'heure doit être entre 0 et 23.",
        RoutineFormWords::ErrCronDay => "Le jour du mois doit être entre 1 et 31.",
        RoutineFormWords::ErrCronMonth => "Le mois doit être entre 1 et 12.",
        RoutineFormWords::ErrCronWeekday => "Le jour de la semaine doit être entre 0 et 7.",
        RoutineFormWords::ErrCronNever => "Cette planification ne s'exécute jamais.",
        RoutineFormWords::ErrInterval => "Toutes les 1 à 59 minutes, ou 1 à 23 heures.",
        RoutineFormWords::ErrZone => "Un fuseau horaire est requis.",
        RoutineFormWords::ErrOncePast => "Choisissez une heure qui n'est pas passée.",
        RoutineFormWords::ErrCloud => {
            "Le cloud ne peut pas exécuter cette routine maintenant : choisissez cet ordinateur."
        },
        RoutineFormWords::ErrRowName => "Chaque ligne avec une valeur doit avoir un nom.",
        RoutineFormWords::ErrRows => "{{rows}} : plusieurs lignes portent ce nom.",
        RoutineFormWords::ErrCredentials => {
            "{{names}} : expiré ou manquant. Enregistrez-le à nouveau dans Identifiants."
        },
        RoutineFormWords::CmdSave => "Enregistrer cette routine",
        RoutineFormWords::CmdCancel => "Fermer le formulaire de la routine",
        RoutineFormWords::CmdDiscard => "Abandonner les modifications de la routine",
        RoutineFormWords::CmdKeep => "Continuer à modifier la routine",
        RoutineFormWords::CmdManual => "Lancer la routine seulement quand je la démarre",
        RoutineFormWords::CmdDaily => "Lancer la routine tous les jours",
        RoutineFormWords::CmdCron => "Écrire le cron de la routine",
        RoutineFormWords::CmdOnce => "Lancer la routine une fois",
        RoutineFormWords::CmdMonday => "Basculer lundi",
        RoutineFormWords::CmdHours => "Compter la cadence en heures",
        RoutineFormWords::CmdAgents => "Choisir l'agent de la routine",
        RoutineFormWords::CmdDefaultAgent => "Utiliser l'agent par défaut",
        RoutineFormWords::CmdModels => "Choisir le modèle de la routine",
        RoutineFormWords::CmdDefaultModel => "Utiliser le modèle par défaut",
        RoutineFormWords::CmdUtc => "Utiliser UTC comme fuseau horaire",
        RoutineFormWords::CmdCloud => "Exécuter la routine dans le cloud",
        RoutineFormWords::CmdFirstCredential => "Joindre ou retirer le premier identifiant",
        RoutineFormWords::CmdActive => "Activer ou désactiver la routine",
        RoutineFormWords::CmdAddInput => "Ajouter une entrée",
        RoutineFormWords::CmdRemoveInput => "Retirer la première entrée",
        RoutineFormWords::CmdAddOutput => "Ajouter une sortie",
        RoutineFormWords::CmdRemoveOutput => "Retirer la première sortie",
        RoutineFormWords::CmdManage => "Ouvrir Identifiants",
        RoutineFormWords::CmdRetry => "Relire le formulaire de la routine",
    }
}
