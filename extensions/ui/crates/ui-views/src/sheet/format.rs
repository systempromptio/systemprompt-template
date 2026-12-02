//! Number formats a cell can take, as the engine's format codes.

/// How a cell's number is shown; a code the grid has no name for is kept
/// as given.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum NumberFormat {
    #[default]
    General,
    Number,
    Currency,
    Percent,
    Date,
    Scientific,
    Custom(String),
}

const GENERAL: &str = "general";
const NUMBER: &str = "#,##0.00";
const CURRENCY: &str = "$#,##0.00";
const PERCENT: &str = "0.00%";
const DATE: &str = "yyyy-mm-dd";
const SCIENTIFIC: &str = "0.00E+00";

impl NumberFormat {
    pub const NAMED: [Self; 6] = [
        Self::General,
        Self::Number,
        Self::Currency,
        Self::Percent,
        Self::Date,
        Self::Scientific,
    ];

    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::General => GENERAL,
            Self::Number => NUMBER,
            Self::Currency => CURRENCY,
            Self::Percent => PERCENT,
            Self::Date => DATE,
            Self::Scientific => SCIENTIFIC,
            Self::Custom(code) => code,
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Self {
        Self::NAMED
            .into_iter()
            .find(|named| named.code().eq_ignore_ascii_case(code))
            .unwrap_or_else(|| Self::Custom(code.to_owned()))
    }
}
