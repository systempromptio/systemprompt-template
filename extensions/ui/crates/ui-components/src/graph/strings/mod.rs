//! The graph's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    // Why: the words a graph says: its empty line and its zoom controls'
    // names.
    pub(crate) enum GraphWords {
        Empty,
        Zoom,
        ZoomIn,
        ZoomOut,
        Reset,
        Legend,
        LegendTone,
        LegendSolid,
        LegendDashed,
        RoleHub,
        RoleLeaf,
        RoleBridge,
        Group,
        DescribeOne,
        DescribeOther,
        ExpandOne,
        ExpandOther,
        Badge,
        ClearFocus,
        Keys,
    }
}

impl Catalogue for GraphWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_language_answers_every_word() {
        crate::locale::parity::assert_parity::<super::GraphWords>();
    }
}
