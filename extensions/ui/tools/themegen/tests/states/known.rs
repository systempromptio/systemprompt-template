//! The state-table shortfalls a brand ships knowingly, each with its measured
//! floor and the reason.

// Why: (theme, scheme, check, measured floor, reason). These brands ship
// their own specs' values; the systemprompt brand has no entry.
pub(super) const KNOWN: &[(&str, &str, &str, f64, &str)] = &[
    (
        "graphite",
        "light",
        "border.divider on surface.app",
        1.16,
        GRAPHITE,
    ),
    (
        "graphite",
        "light",
        "border.subtle on surface.app",
        1.27,
        GRAPHITE,
    ),
    (
        "graphite",
        "light",
        "border.divider on surface.raised",
        1.24,
        GRAPHITE,
    ),
    (
        "graphite",
        "dark",
        "border.divider on surface.app",
        1.15,
        GRAPHITE,
    ),
    (
        "graphite",
        "dark",
        "border.divider on surface.raised",
        1.04,
        GRAPHITE,
    ),
    (
        "graphite",
        "dark",
        "border.subtle on surface.raised",
        1.21,
        GRAPHITE,
    ),
    (
        "dynwork",
        "light",
        "border.divider on surface.app",
        1.05,
        DYNWORK,
    ),
    (
        "dynwork",
        "light",
        "border.subtle on surface.app",
        1.05,
        DYNWORK,
    ),
    (
        "dynwork",
        "light",
        "border.divider on surface.raised",
        1.23,
        DYNWORK,
    ),
    (
        "dynwork",
        "light",
        "border.subtle on surface.raised",
        1.23,
        DYNWORK,
    ),
    (
        "dynwork",
        "light",
        "text.secondary on interaction.selected over surface.app",
        4.11,
        DYNWORK,
    ),
    (
        "dynwork",
        "light",
        "control.placeholder on surface.hover",
        4.36,
        DYNWORK,
    ),
    (
        "dynwork",
        "dark",
        "border.divider on surface.app",
        1.24,
        DYNWORK,
    ),
    (
        "dynwork",
        "dark",
        "border.subtle on surface.app",
        1.24,
        DYNWORK,
    ),
];

const GRAPHITE: &str = "graphite keeps its quiet rules; a brand ruling, not this table's";
const DYNWORK: &str = "DynWork ships its spec's colours as declared";
