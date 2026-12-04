//! The groups and people a reference may name, held for the frame being
//! drawn so a `#word` or `@word` only becomes a chip when it is real.

use std::cell::RefCell;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KnownReferences {
    pub groups: Vec<String>,
    pub people: Vec<String>,
}

impl KnownReferences {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.people.is_empty()
    }
}

thread_local! {
    static KNOWN: RefCell<KnownReferences> = const {
        RefCell::new(KnownReferences {
            groups: Vec::new(),
            people: Vec::new(),
        })
    };
}

pub fn set_known(known: KnownReferences) {
    KNOWN.with(|k| *k.borrow_mut() = known);
}

#[must_use]
pub fn with_known<R>(f: impl FnOnce(&KnownReferences) -> R) -> R {
    KNOWN.with(|k| f(&k.borrow()))
}
