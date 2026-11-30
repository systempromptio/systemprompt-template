//! The destination registry, `destinations.tsv`, read into the build: one
//! line per destination (route, accessible label, screens), and the
//! reserved `drawer` line naming the control that opens the drawer. The
//! parity gate and the device tour read the same file, so the routes and
//! labels they tap are the ones the shell draws.

const REGISTRY: &str = include_str!("destinations.tsv");

pub const DRAWER: &str = "drawer";
pub const SIGN_IN: &str = "sign_in";

/// One line of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub route: &'static str,
    pub label: &'static str,
    pub screens: &'static str,
}

/// Every line of the registry, comments and blank lines left out; a line
/// without three tab-separated fields is not an entry.
pub fn entries() -> impl Iterator<Item = Entry> {
    REGISTRY
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let entry = Entry {
                route: fields.next()?.trim(),
                label: fields.next()?.trim(),
                screens: fields.next()?.trim(),
            };
            fields.next().is_none().then_some(entry)
        })
}

#[must_use]
pub fn entry(route: &str) -> Option<Entry> {
    entries().find(|entry| entry.route == route)
}

#[cfg(test)]
mod tests {
    use super::super::destinations::ALL;
    use super::*;

    #[test]
    fn every_line_is_an_entry_with_a_route_and_a_label() {
        let lines = REGISTRY
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
            .count();
        assert_eq!(entries().count(), lines);
        for entry in entries() {
            assert!(
                !entry.route.is_empty()
                    && entry
                        .route
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c == '_')
            );
            assert!(!entry.label.is_empty(), "{} has no label", entry.route);
        }
        assert!(entry(DRAWER).is_some_and(|drawer| drawer.screens.is_empty()));
    }

    #[test]
    fn the_registry_names_exactly_the_destinations_the_build_draws() {
        for destination in ALL {
            let line = entry(destination.id());
            assert_eq!(
                line.map(|e| e.label),
                Some(destination.label()),
                "{}",
                destination.id()
            );
        }
        for line in entries().filter(|e| e.route != DRAWER && e.route != SIGN_IN) {
            assert!(
                ALL.iter().any(|d| d.id() == line.route),
                "{} is registered but not drawn",
                line.route
            );
        }
    }
}
