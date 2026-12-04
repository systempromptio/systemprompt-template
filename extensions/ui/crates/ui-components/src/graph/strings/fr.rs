//! The words in French.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Aucun lien à dessiner pour l'instant",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Zoom avant",
        GraphWords::ZoomOut => "Zoom arrière",
        GraphWords::Reset => "Réinitialiser la vue",
        GraphWords::Legend => "Légende",
        GraphWords::LegendTone => "{{label}}, couleur",
        GraphWords::LegendSolid => "{{label}}, trait plein",
        GraphWords::LegendDashed => "{{label}}, trait pointillé",
        GraphWords::RoleHub => "Pôle",
        GraphWords::RoleLeaf => "Élément",
        GraphWords::RoleBridge => "Lien",
        GraphWords::Group => "Groupe {{number}}",
        GraphWords::DescribeOne => "{{name}}: {{role}} dans {{group}}, {{count}} connexion",
        GraphWords::DescribeOther => "{{name}}: {{role}} dans {{group}}, {{count}} connexions",
        GraphWords::ExpandOne => "Afficher {{count}} nœud masqué",
        GraphWords::ExpandOther => "Afficher {{count}} nœuds masqués",
        GraphWords::Badge => "+{{count}}",
        GraphWords::ClearFocus => "Tout afficher",
        GraphWords::Keys => {
            "Les flèches passent d'un voisin à l'autre, F met en avant, E déplie ou replie, plus et moins zooment, 0 cadre, Échap efface"
        },
    }
}
