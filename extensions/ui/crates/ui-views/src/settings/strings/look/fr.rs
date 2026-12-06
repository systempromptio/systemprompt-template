//! The settings sections' names and the appearance page's words in French.

use super::LookWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: LookWords) -> &'static str {
    match key {
        LookWords::TabAccount => "Compte",
        LookWords::TabModels => "Modèles",
        LookWords::TabAgents => "Agents",
        LookWords::TabServers => "Serveurs",
        LookWords::TabPermissions => "Autorisations",
        LookWords::TabShortcuts => "Raccourcis",
        LookWords::AboutAccount => {
            "Qui est connecté, à quelle instance, et la politique sous laquelle cette fenêtre fonctionne."
        },
        LookWords::AboutModels => {
            "Les modèles que cette instance vous propose ; celui par défaut démarre chaque nouvelle session."
        },
        LookWords::AboutAgents => {
            "L'agent qui ouvre chaque session, les sous-agents qu'il peut appeler et vos compétences."
        },
        LookWords::AboutServers => {
            "Les serveurs MCP que ce projet démarre et les outils qu'ils ajoutent."
        },
        LookWords::AboutPermissions => {
            "Ce qu'un outil peut faire sans demander : chaque règle autorise, demande ou refuse."
        },
        LookWords::AboutAppearance => {
            "Le jeu de couleurs et le thème, la mise en page de la conversation, le texte et les animations."
        },
        LookWords::AboutNotifications => {
            "Ce qui parvient à cet appareil quand l'application n'est pas au premier plan."
        },
        LookWords::AboutShortcuts => "Tous les raccourcis clavier, par action ou par touche.",
        LookWords::AboutUpdates => {
            "La version en cours, son canal et la façon dont arrivent les nouvelles versions."
        },
        LookWords::AboutAbout => {
            "La version, le build et le cœur sur lesquels cette application fonctionne."
        },
        LookWords::Scheme => "Jeu de couleurs",
        LookWords::Brand => "Marque",
        LookWords::ColourTheme => "Thème de couleurs",
        LookWords::GroupTheme => "Thème",
        LookWords::GroupLayout => "Mise en page",
        LookWords::GroupConversation => "Conversation",
        LookWords::GroupText => "Texte",
        LookWords::GroupMotion => "Animations",
        LookWords::GroupLanguage => "Langue",
        LookWords::AppLanguage => "Langue de l'application",
        LookWords::Timeline => "Largeur de la conversation",
        LookWords::FollowUp => "Messages pendant une exécution",
        LookWords::CollapseLong => "Replier les messages longs",
        LookWords::CollapseLongAbout => {
            "Affiche le début d'un long message, avec un moyen de le déplier"
        },
        LookWords::WrapCode => "Renvoyer à la ligne dans le code",
        LookWords::WrapCodeAbout => {
            "Renvoie les longues lignes de code à la ligne au lieu de défiler sur le côté"
        },
        LookWords::ShowAgent => "Afficher l'agent",
        LookWords::ShowAgentAbout => "Affiche le nom de l'agent sur chaque réponse",
        LookWords::UiFont => "Police de l'interface",
        LookWords::UiFontHint => "Un nom de famille de police ; laissez vide pour celle du thème",
        LookWords::CodeFont => "Police du code",
        LookWords::CodeFontHint => {
            "Un nom de police à chasse fixe ; laissez vide pour celle du thème"
        },
        LookWords::ThemeFont => "Police du thème",
        LookWords::FontSize => "Taille du texte",
        LookWords::ChatSize => "Taille du texte de la conversation",
        LookWords::ChatNormal => "Normale",
        LookWords::ChatNormalAbout => "La conversation à la taille du reste de la fenêtre",
        LookWords::ChatLargeAbout => {
            "La conversation un cran plus grande ; le reste de la fenêtre ne change pas"
        },
        LookWords::ChatVeryLargeAbout => {
            "La conversation deux crans plus grande ; le reste de la fenêtre ne change pas"
        },
        LookWords::Zoom => "Zoom",
        LookWords::ReduceMotion => "Réduire les animations",
        LookWords::Focused => "Étroite",
        LookWords::FocusedAbout => "Une colonne étroite, idéale pour lire du texte",
        LookWords::Comfortable => "Confortable",
        LookWords::ComfortableAbout => "De la place pour le texte et le code côte à côte",
        LookWords::Wide => "Large",
        LookWords::WideAbout => "La colonne la plus large, pour les diffs et les tableaux",
        LookWords::Queue => "File d'attente",
        LookWords::QueueAbout => {
            "Un message envoyé pendant une exécution attend la fin de celle-ci"
        },
        LookWords::Steer => "Réorienter",
        LookWords::SteerAbout => "Un message envoyé pendant une exécution rejoint le tour en cours",
        LookWords::System => "Système",
        LookWords::SystemAbout => "Suit le réglage du système",
        LookWords::MotionOn => "Activé",
        LookWords::MotionOnAbout => "Limite les animations au minimum",
        LookWords::MotionOff => "Désactivé",
        LookWords::MotionOffAbout => "Affiche toutes les animations",
        LookWords::SizeSmall => "Petite",
        LookWords::SizeDefault => "Par défaut",
        LookWords::ChatLarge | LookWords::SizeLarge => "Grande",
        LookWords::SizeLarger => "Plus grande",
        LookWords::ChatVeryLarge | LookWords::SizeLargest => "Très grande",
        LookWords::ZoomPercent => "{{percent}} %",
        LookWords::Light => "Clair",
        LookWords::Dark => "Sombre",
        LookWords::GroupSidebar => "Barre latérale",
        LookWords::SidebarAbout => {
            "Les destinations épinglées apparaissent dans la barre latérale dans cet ordre ; les autres sont sous Plus."
        },
        LookWords::SidebarMoveUp => "Monter",
        LookWords::SidebarMoveDown => "Descendre",
        LookWords::SidebarSettingsLocked => "Toujours en dernier",
        LookWords::SidebarSettings => "Réglages",
    }
}
