//! The knowledge base's words in French.

use super::KnowledgeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Title => "Brain",
        KnowledgeWords::Description => {
            "La documentation d'Odoo Knowledge, dans les espaces que votre utilisateur Odoo peut ouvrir."
        },
        KnowledgeWords::Search => "Rechercher dans les connaissances",
        KnowledgeWords::SearchHint => {
            "Posez une question complète, par exemple « combien de temps les sauvegardes sont-elles conservées »."
        },
        KnowledgeWords::SearchEmpty => {
            "Aucun document ne correspond. Essayez une question, par exemple « combien de temps les sauvegardes sont-elles conservées »."
        },
        KnowledgeWords::SearchResults => "Résultats de la recherche",
        KnowledgeWords::Tree => "Documents",
        KnowledgeWords::FooterTitle => "Odoo Knowledge",
        KnowledgeWords::FooterText => {
            "En tant que {{user}}. Vous voyez ce que votre utilisateur Odoo peut voir."
        },
        KnowledgeWords::Access => "Accès",
        KnowledgeWords::Edit => "Modifier",
        KnowledgeWords::EditLocked => "Modifiez-le à sa source Git",
        KnowledgeWords::EditNoRights => "Vous pouvez lire ce document, pas le modifier",
        KnowledgeWords::Save => "Enregistrer",
        KnowledgeWords::Cancel => "Annuler",
        KnowledgeWords::Source => "Source Markdown",
        KnowledgeWords::Editor => "Modifier le Markdown",
        KnowledgeWords::Mode => "Vue du document",
        KnowledgeWords::ModeView => "Aperçu",
        KnowledgeWords::ModeMarkdown => "Markdown",
        KnowledgeWords::Language => "Langue",
        KnowledgeWords::OriginManaged => "Git",
        KnowledgeWords::OriginMirror => "Git, lecture seule",
        KnowledgeWords::OriginNative => "Natif",
        KnowledgeWords::MetaType => "Type",
        KnowledgeWords::MetaOwner => "Responsable",
        KnowledgeWords::MetaCanon => "État canonique",
        KnowledgeWords::MetaUpdated => "Mis à jour",
        KnowledgeWords::CanonVerified => "Vérifié jusqu'au {{date}}",
        KnowledgeWords::CanonDraft => "Brouillon, personne ne l'a encore signé",
        KnowledgeWords::CanonSource => "Maintenu par la source",
        KnowledgeWords::NoticeSaved => "Enregistré dans Odoo.",
        KnowledgeWords::NoticeSavedText => {
            "La dernière modification arrive dans {{repo}} avec la prochaine publication planifiée. Vous n'avez rien à faire."
        },
        KnowledgeWords::NoticeMirror => "Copié depuis Git, lecture seule.",
        KnowledgeWords::NoticeMirrorText => {
            "Modifiez-le à sa source : {{repo}}. Odoo récupère le changement à la prochaine synchronisation."
        },
        KnowledgeWords::AccessLede => {
            "Odoo Knowledge décide qui peut ouvrir et modifier ce document. Vous : {{role}}."
        },
        KnowledgeWords::AccessMirror => {
            "Lecture seule pour tout le monde dans Odoo, car le document est copié depuis Git. L'accès en écriture se gère dans le dépôt."
        },
        KnowledgeWords::AccessInherited => "Hérité",
        KnowledgeWords::AccessExplicit => "Explicite",
        KnowledgeWords::AccessFromSpace => "Depuis {{space}}",
        KnowledgeWords::AccessFromDoc => "Défini sur ce document",
        KnowledgeWords::AccessRole => "Accès pour {{group}}",
        KnowledgeWords::AccessShare => "Partager avec un groupe",
        KnowledgeWords::RoleRead => "Peut lire",
        KnowledgeWords::RoleEdit => "Peut modifier",
        KnowledgeWords::Loading => "Chargement du brain",
        KnowledgeWords::OfflineTitle => "Vous êtes hors ligne",
        KnowledgeWords::Offline => "Le brain est injoignable pour le moment.",
        KnowledgeWords::NextOffline => {
            "Ce qui est déjà chargé reste affiché ; les modifications attendent la connexion."
        },
        KnowledgeWords::DeniedTitle => "Aucun accès",
        KnowledgeWords::Denied => "Votre compte ne peut pas ouvrir le brain.",
        KnowledgeWords::DeniedRule => "Votre compte ne peut pas ouvrir le brain ({{rule}}).",
        KnowledgeWords::NextDenied => "Demandez l’accès à un administrateur.",
        KnowledgeWords::FailedTitle => "Le brain ne s’est pas chargé",
        KnowledgeWords::NextFailed => "Réessayez dans un instant.",
        KnowledgeWords::Retry => "Réessayer",
        KnowledgeWords::Spaces => "Espaces",
        KnowledgeWords::TreeEmpty => "Aucun espace pour le moment.",
        KnowledgeWords::TreeEmptyLine => {
            "Les espaces partagés avec vous s'affichent ici, chacun avec ses documents."
        },
        KnowledgeWords::SpaceEmpty => "Cet espace n'a pas encore de documents.",
        KnowledgeWords::ChildrenLoading => "Chargement des documents",
        KnowledgeWords::ChildrenFailed => "Ces documents ne se sont pas chargés.",
        KnowledgeWords::Folder => "Dossier",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::OpenNow => "Ouvert",
        KnowledgeWords::ReadOnly => "Lecture seule",
        KnowledgeWords::NewDocument => "Nouveau document",
        KnowledgeWords::NewFolder => "Nouveau dossier",
        KnowledgeWords::NewIn => "Nouveau dans {{name}}",
        KnowledgeWords::Rename => "Renommer",
        KnowledgeWords::RenameField => "Nouveau nom pour {{name}}",
        KnowledgeWords::Trash => "Mettre à la corbeille",
        KnowledgeWords::Restore => "Restaurer",
        KnowledgeWords::TrashTitle => "Corbeille",
        KnowledgeWords::ShowTrash => "Afficher la corbeille",
        KnowledgeWords::HideTrash => "Masquer la corbeille",
        KnowledgeWords::TrashEmpty => "La corbeille est vide.",
        KnowledgeWords::TrashedFrom => "Était dans {{space}}",
        KnowledgeWords::MoveList => "Documents de {{space}}, faites-en glisser un pour le déplacer",
        KnowledgeWords::Expand => "Déplier {{name}}",
        KnowledgeWords::Collapse => "Replier {{name}}",
        KnowledgeWords::CmdOpen => "Ouvrir le document",
        KnowledgeWords::CmdFocus => "Aller au document dans l’arbre",
        KnowledgeWords::CmdExpand => "Déplier le dossier",
        KnowledgeWords::CmdCollapse => "Replier le dossier",
        KnowledgeWords::CmdNextRow => "Document suivant dans l’arbre",
        KnowledgeWords::CmdPreviousRow => "Document précédent dans l’arbre",
        KnowledgeWords::CmdFirstRow => "Premier document de l’arbre",
        KnowledgeWords::CmdLastRow => "Dernier document de l’arbre",
        KnowledgeWords::CmdNewDocument => "Nouveau document dans le brain",
        KnowledgeWords::CmdNewFolder => "Nouveau dossier dans le brain",
        KnowledgeWords::CmdRename => "Renommer le document",
        KnowledgeWords::CmdSaveRename => "Enregistrer le nouveau nom",
        KnowledgeWords::CmdCancelRename => "Garder l'ancien nom",
        KnowledgeWords::CmdTrash => "Mettre le document à la corbeille",
        KnowledgeWords::CmdRestore => "Restaurer le document",
        KnowledgeWords::CmdToggleTrash => "Afficher ou masquer la corbeille du brain",
        KnowledgeWords::CmdRetryTree => "Recharger le brain",
        KnowledgeWords::CmdRetryChildren => "Recharger le dossier",
        KnowledgeWords::Ask => "Demander",
        KnowledgeWords::Clear => "Effacer la recherche",
        KnowledgeWords::Searching => "Recherche dans le brain",
        KnowledgeWords::ResultCount => "{{count}} résultats",
        KnowledgeWords::ResultIn => "{{title}}, dans {{space}}",
        KnowledgeWords::TextOnly => {
            "Recherche par mots seulement : la recherche par le sens est indisponible pour le moment."
        },
        KnowledgeWords::Filters => "Filtres",
        KnowledgeWords::ShowFilters => "Afficher les filtres",
        KnowledgeWords::HideFilters => "Masquer les filtres",
        KnowledgeWords::AllSpaces => "Tous les espaces",
        KnowledgeWords::AnyLanguage => "Toutes les langues",
        KnowledgeWords::AnswerTitle => "Réponse",
        KnowledgeWords::Asking => "Rédaction de la réponse",
        KnowledgeWords::Sources => "Sources",
        KnowledgeWords::Citation => "[{{number}}] {{title}}",
        KnowledgeWords::NotFoundTitle => "Pas de réponse dans le brain",
        KnowledgeWords::NotFound => {
            "Aucun document du brain ne répond à cela. Essayez d’autres mots ou élargissez les filtres."
        },
        KnowledgeWords::AnswerFailed => "La réponse n'a pas pu être rédigée.",
        KnowledgeWords::CmdAsk => "Interroger le brain",
        KnowledgeWords::CmdClear => "Effacer la recherche du brain",
        KnowledgeWords::CmdOpenResult => "Ouvrir le résultat",
        KnowledgeWords::CmdNextResult => "Résultat suivant",
        KnowledgeWords::CmdPreviousResult => "Résultat précédent",
        KnowledgeWords::CmdToggleFilters => "Afficher ou masquer les filtres de recherche",
        KnowledgeWords::CmdToggleSpace => "Rechercher ou non dans un espace",
        KnowledgeWords::CmdPickLanguage => "Rechercher dans une langue",
        KnowledgeWords::CmdAnyLanguage => "Rechercher dans toutes les langues",
        KnowledgeWords::CmdRetrySearch => "Relancer la recherche",
        KnowledgeWords::PageTitle => "Connaissances",
        KnowledgeWords::PageDescription => {
            "Les documents de votre équipe dans des espaces : cherchez-les et interrogez-les, lisez-les et modifiez-les, et choisissez qui voit chacun."
        },
    }
}
