//! One cell of the tour's matrix: a brand in a scheme, with motion full or
//! reduced, in a size class.

use systemprompt_ui_components::environment::Environment;
pub use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;

// Why: compact is a phone held upright, 390 by 844 points; wide a large
// desktop display, 1440 by 900, where the kit lays out its third column.
pub const COMPACT: (f32, f32) = (390.0, 844.0);
pub const WIDE: (f32, f32) = (1440.0, 900.0);

// Why: the environment columns a subject is captured in
// (`capture::start_with`): the headless default, opaque and still, for the
// CPU renderer and reduced transparency, and a live material with the
// signature moments, for the GPU renderer on Windows 11.
pub const OPAQUE: Environment = Environment {
    material: false,
    translucent: false,
    effects: false,
    reduced_motion: false,
};
pub const EFFECTS: Environment = Environment {
    material: true,
    translucent: true,
    effects: true,
    reduced_motion: false,
};
pub const ENVIRONMENTS: [(&str, Environment); 2] = [("opaque", OPAQUE), ("effects", EFFECTS)];

/// Whether the system asks for reduced motion in this cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Full,
    Reduced,
}

// Why: Regular keeps the subject's own viewport, so a story or state sized
// for its content stays as it was; the other classes take a fixed one.
pub const fn viewport(size: SizeClass, regular: (f32, f32)) -> (f32, f32) {
    match size {
        SizeClass::Regular => regular,
        SizeClass::Compact => COMPACT,
        SizeClass::Wide => WIDE,
    }
}

pub const fn size_id(size: SizeClass) -> &'static str {
    match size {
        SizeClass::Compact => "compact",
        SizeClass::Regular => "regular",
        SizeClass::Wide => "wide",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub brand: Embedded,
    pub dark: bool,
    pub motion: Motion,
    pub size: SizeClass,
}

impl Cell {
    pub const fn new(brand: Embedded, dark: bool) -> Self {
        Self {
            brand,
            dark,
            motion: Motion::Full,
            size: SizeClass::Regular,
        }
    }

    pub const fn scheme(self) -> &'static str {
        if self.dark { "dark" } else { "light" }
    }

    // Why: a column at its default adds nothing to the name, so the gallery's
    // tree files keep their `<brand>-<scheme>` names.
    pub fn name(self) -> String {
        let mut name = format!("{}-{}", self.brand.id(), self.scheme());
        if self.motion == Motion::Reduced {
            name.push_str("-reduced");
        }
        if self.size != SizeClass::Regular {
            name.push('-');
            name.push_str(size_id(self.size));
        }
        name
    }

    pub fn describe(self) -> String {
        let motion = match self.motion {
            Motion::Full => "full",
            Motion::Reduced => "reduced",
        };
        format!(
            "scheme {} brand {} motion {motion} size {}",
            self.scheme(),
            self.brand.id(),
            size_id(self.size)
        )
    }
}

// Why: the reference brand in light first, so an update writes from it and
// the other cells are checked against what it wrote.
pub const BRAND_SCHEME: [Cell; 4] = [
    Cell::new(Embedded::Systemprompt, false),
    Cell::new(Embedded::Systemprompt, true),
    Cell::new(Embedded::Graphite, false),
    Cell::new(Embedded::Graphite, true),
];

// Why: regular size and full motion come first, so with light listed first
// the reference cell leads and an update writes from it.
pub fn matrix(schemes: &[bool]) -> Vec<Cell> {
    let mut cells = Vec::new();
    for size in [SizeClass::Regular, SizeClass::Compact, SizeClass::Wide] {
        for motion in [Motion::Full, Motion::Reduced] {
            for &dark in schemes {
                for brand in Embedded::ALL {
                    cells.push(Cell {
                        brand,
                        dark,
                        motion,
                        size,
                    });
                }
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_columns_leave_the_name_alone() {
        assert_eq!(BRAND_SCHEME[1].name(), "systemprompt-dark");
        let cell = Cell {
            motion: Motion::Reduced,
            size: SizeClass::Compact,
            ..BRAND_SCHEME[2]
        };
        assert_eq!(cell.name(), "graphite-light-reduced-compact");
    }

    #[test]
    fn the_matrix_covers_every_column_once() {
        // Why: two schemes, two motions and three sizes for each brand.
        let per_brand = 12;
        let cells = matrix(&[false, true]);
        assert_eq!(cells.len(), per_brand * Embedded::ALL.len());
        assert_eq!(cells[0], BRAND_SCHEME[0]);
        let mut names: Vec<String> = cells.iter().map(|c| c.name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), per_brand * Embedded::ALL.len());
        assert!(names.contains(&"graphite-dark-reduced-wide".to_owned()));
    }
}
