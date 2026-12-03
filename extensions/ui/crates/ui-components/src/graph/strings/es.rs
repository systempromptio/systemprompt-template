//! The words in Spanish.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Todavía no hay conexiones que dibujar",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Acercar",
        GraphWords::ZoomOut => "Alejar",
        GraphWords::Reset => "Restablecer la vista",
        GraphWords::Legend => "Leyenda",
        GraphWords::LegendTone => "{{label}}, color",
        GraphWords::LegendSolid => "{{label}}, línea continua",
        GraphWords::LegendDashed => "{{label}}, línea discontinua",
        GraphWords::RoleHub => "Centro",
        GraphWords::RoleLeaf => "Elemento",
        GraphWords::RoleBridge => "Enlace",
        GraphWords::Group => "Grupo {{number}}",
        GraphWords::DescribeOne => "{{name}}: {{role}} en {{group}}, {{count}} conexión",
        GraphWords::DescribeOther => "{{name}}: {{role}} en {{group}}, {{count}} conexiones",
        GraphWords::ExpandOne => "Mostrar {{count}} nodo oculto",
        GraphWords::ExpandOther => "Mostrar {{count}} nodos ocultos",
        GraphWords::Badge => "+{{count}}",
        GraphWords::ClearFocus => "Mostrar todo",
        GraphWords::Keys => {
            "Las flechas pasan entre vecinos, F enfoca, E expande o contrae, más y menos hacen zoom, 0 encuadra, Escape borra"
        },
    }
}
