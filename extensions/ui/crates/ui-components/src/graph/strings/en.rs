//! The words in English.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "No connections to draw yet",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Zoom in",
        GraphWords::ZoomOut => "Zoom out",
        GraphWords::Reset => "Reset the view",
        GraphWords::Legend => "Legend",
        GraphWords::LegendTone => "{{label}}, colour",
        GraphWords::LegendSolid => "{{label}}, solid line",
        GraphWords::LegendDashed => "{{label}}, dashed line",
        GraphWords::RoleHub => "Hub",
        GraphWords::RoleLeaf => "Item",
        GraphWords::RoleBridge => "Link",
        GraphWords::Group => "Group {{number}}",
        GraphWords::DescribeOne => "{{name}}: {{role}} in {{group}}, {{count}} connection",
        GraphWords::DescribeOther => "{{name}}: {{role}} in {{group}}, {{count}} connections",
        GraphWords::ExpandOne => "Show {{count}} hidden node",
        GraphWords::ExpandOther => "Show {{count}} hidden nodes",
        GraphWords::Badge => "+{{count}}",
        GraphWords::ClearFocus => "Show everything",
        GraphWords::Keys => {
            "Arrows move between neighbours, F focuses, E expands or collapses, plus and minus zoom, 0 fits, Escape clears"
        },
    }
}
