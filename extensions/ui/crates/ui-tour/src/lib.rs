//! The headless tour shared by the gallery and the desktop host: a subject is
//! driven in Rune's in-process runtime for each cell of a matrix (brand,
//! scheme, motion, size class), its accessibility tree, geometry and focus
//! captured, and checked against an expectation kept as JSON (gate G7) and
//! against the native bar's rules, which every subject keeps.

pub mod capture;
pub mod cell;
pub mod drawn;
pub mod error;
pub mod expect;
pub mod files;
pub mod layout;
pub mod native;
pub mod probe;
pub mod rules;
pub mod script;
pub mod tree;
pub mod witness;

pub use capture::{Capture, View};
pub use cell::{Cell, Motion, SizeClass};
pub use error::{RuleViolation, TourError};
pub use expect::{Expectation, Subject};
pub use rules::Rule;
pub use script::{Press, Script, Step};
