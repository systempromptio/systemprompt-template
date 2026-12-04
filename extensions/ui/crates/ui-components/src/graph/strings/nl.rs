//! The words in Dutch.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Nog geen verbanden om te tekenen",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Inzoomen",
        GraphWords::ZoomOut => "Uitzoomen",
        GraphWords::Reset => "Weergave herstellen",
        GraphWords::Legend => "Legenda",
        GraphWords::LegendTone => "{{label}}, kleur",
        GraphWords::LegendSolid => "{{label}}, doorgetrokken lijn",
        GraphWords::LegendDashed => "{{label}}, stippellijn",
        GraphWords::RoleHub => "Knooppunt",
        GraphWords::RoleLeaf => "Item",
        GraphWords::RoleBridge => "Verbinding",
        GraphWords::Group => "Groep {{number}}",
        GraphWords::DescribeOne => "{{name}}: {{role}} in {{group}}, {{count}} verband",
        GraphWords::DescribeOther => "{{name}}: {{role}} in {{group}}, {{count}} verbanden",
        GraphWords::ExpandOne => "{{count}} verborgen knoop tonen",
        GraphWords::ExpandOther => "{{count}} verborgen knopen tonen",
        GraphWords::Badge => "+{{count}}",
        GraphWords::ClearFocus => "Alles tonen",
        GraphWords::Keys => {
            "Pijlen gaan tussen buren, F richt de aandacht, E klapt uit of in, plus en min zoomen, 0 past in beeld, Escape wist"
        },
    }
}
