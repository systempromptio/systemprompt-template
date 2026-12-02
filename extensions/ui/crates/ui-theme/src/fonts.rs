//! The brands embedded at build time: their declarations and font files.
//!
//! Font files are embedded by brand. A declared family name is the site's
//! `@font-face` name (`OpenSans`); the file registers under its own family
//! name (`Open Sans`), so each brand carries that pair too. Rune reads
//! TrueType and OpenType only, so the brand's `fonts/` directory holds each
//! face as TrueType beside the WOFF2 the web serves, and this crate embeds
//! the TrueType files from there and keeps none of its own.

/// A brand whose declaration and fonts are compiled into the binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Embedded {
    Systemprompt,
    Graphite,
    Dynwork,
}

pub(crate) struct Faces {
    pub(crate) files: &'static [&'static [u8]],
    pub(crate) families: &'static [(&'static str, &'static str)],
}

const SYSTEMPROMPT: Faces = Faces {
    files: &[
        include_bytes!("../../../themes/systemprompt/fonts/OpenSans/OpenSans-Regular.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/OpenSans/OpenSans-Medium.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/OpenSans/OpenSans-SemiBold.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/OpenSans/OpenSans-Bold.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/Inter/Inter-Regular.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/Inter/Inter-Medium.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/Inter/Inter-SemiBold.ttf"),
        include_bytes!("../../../themes/systemprompt/fonts/Inter/Inter-Bold.ttf"),
    ],
    families: &[("OpenSans", "Open Sans"), ("Inter", "Inter")],
};

const DYNWORK: Faces = Faces {
    files: &[
        include_bytes!("../../../themes/dynwork/fonts/ReadexPro/ReadexPro.ttf"),
        include_bytes!("../../../themes/dynwork/fonts/JetBrainsMono/JetBrainsMono.ttf"),
    ],
    families: &[
        ("Readex Pro", "Readex Pro"),
        ("JetBrains Mono", "JetBrains Mono"),
    ],
};

const NONE: Faces = Faces {
    files: &[],
    families: &[],
};

impl Embedded {
    pub const ALL: [Self; 3] = [Self::Systemprompt, Self::Graphite, Self::Dynwork];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Systemprompt => "systemprompt",
            Self::Graphite => "graphite",
            Self::Dynwork => "dynwork",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|brand| brand.id() == id)
    }

    pub const fn declaration(self) -> &'static str {
        match self {
            Self::Systemprompt => include_str!("../../../themes/systemprompt/theme.json"),
            Self::Graphite => include_str!("../../../themes/graphite/theme.json"),
            Self::Dynwork => include_str!("../../../themes/dynwork/theme.json"),
        }
    }

    // Why: whether the brand takes the system's accent for its primary
    // action and focus ring. Graphite is a neutral brand and follows it;
    // systemprompt keeps its own orange. Interim until the declaration
    // carries the flag (core's ThemeDecl refuses unknown keys).
    pub const fn follows_system_accent(self) -> bool {
        matches!(self, Self::Graphite)
    }

    pub(crate) const fn faces(self) -> &'static Faces {
        match self {
            Self::Systemprompt => &SYSTEMPROMPT,
            Self::Graphite => &NONE,
            Self::Dynwork => &DYNWORK,
        }
    }
}

impl Faces {
    pub(crate) const fn none() -> &'static Self {
        &NONE
    }

    pub(crate) fn css_list(&self, declared: &[String]) -> String {
        declared
            .iter()
            .map(|name| {
                let family = self
                    .families
                    .iter()
                    .find(|(alias, _)| alias == name)
                    .map_or(name.as_str(), |(_, family)| family);
                if family.contains(' ') {
                    format!("\"{family}\"")
                } else {
                    family.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}
