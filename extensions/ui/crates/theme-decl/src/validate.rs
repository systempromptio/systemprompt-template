//! Contrast pairs measured against both schemes of a resolved theme.
//!
//! Each pair is a foreground role measured on a background role with a kind
//! that sets its threshold: body text 4.5:1, large text 3:1, and icons,
//! borders and the focus ring at the 3:1 non-text minimum. A translucent
//! foreground is composited over its background; a translucent background is
//! first composited over the scheme's `surface.app`. A pair that falls short
//! is waived when the theme lists a waiver for it whose floor the ratio
//! still meets; every waiver that waives nothing is itself a violation. A
//! web easing that overshoots without declaring `bounce` is a violation, so
//! no motion overshoots unless its token says it does. Role
//! completeness and reference cycles are settled earlier, by the types and by
//! `resolve`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;

use crate::color::{AA_LARGE, AA_TEXT, Rgba, contrast_ratio};
use crate::error::SchemeName;
use crate::names::TokenName;
use crate::pairs::contrast_pairs;
use crate::resolve::{ResolvedColor, ResolvedTheme};
use crate::roles::{Role, Scheme, SurfaceRole};
use crate::waiver::Waiver;

/// What a contrast pair protects, which sets its threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PairKind {
    Text,
    LargeText,
    Icon,
    Border,
    Focus,
}

impl PairKind {
    #[must_use]
    pub const fn threshold(self) -> f64 {
        match self {
            Self::Text => AA_TEXT,
            Self::LargeText | Self::Icon | Self::Border | Self::Focus => AA_LARGE,
        }
    }
}

/// One row of the contrast table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContrastPair {
    pub fg: Role,
    pub bg: Role,
    pub kind: PairKind,
}

/// A pair that falls short in one scheme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortfall {
    pub scheme: SchemeName,
    pub pair: ContrastPair,
    pub ratio: f64,
    pub threshold: f64,
}

impl fmt::Display for Shortfall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} on {} is {:.2}:1, needs {} ({:?})",
            self.scheme, self.pair.fg, self.pair.bg, self.ratio, self.threshold, self.pair.kind
        )
    }
}

/// A shortfall the theme accepts through a waiver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waived {
    pub shortfall: Shortfall,
    pub floor: f64,
}

/// What fails validation.
///
/// A shortfall with no waiver; a stale waiver, whose
/// pair now passes; a broken waiver, whose pair measures below its floor; a
/// waiver naming a pair the table does not have; a repeated waiver; an
/// easing that overshoots without declaring bounce; and a declared danger
/// fill that white text does not reach 4.5:1 on.
#[derive(Debug, Clone, PartialEq)]
pub enum Violation {
    Shortfall(Shortfall),
    StaleWaiver {
        waiver: Waiver,
        ratio: f64,
    },
    BrokenWaiver {
        waiver: Waiver,
        shortfall: Shortfall,
    },
    UnknownWaiver {
        waiver: Waiver,
    },
    DuplicateWaiver {
        waiver: Waiver,
    },
    UndeclaredBounce {
        easing: TokenName,
    },
    DangerFill {
        scheme: SchemeName,
        ratio: f64,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shortfall(shortfall) => shortfall.fmt(f),
            Self::StaleWaiver { waiver, ratio } => {
                write!(f, "{waiver} is stale: the pair passes at {ratio:.2}:1")
            },
            Self::BrokenWaiver { waiver, shortfall } => {
                write!(f, "{waiver} is broken: {shortfall}, below the floor")
            },
            Self::UnknownWaiver { waiver } => {
                write!(f, "{waiver} names no pair in the contrast table")
            },
            Self::DuplicateWaiver { waiver } => write!(f, "{waiver} repeats an earlier waiver"),
            Self::UndeclaredBounce { easing } => {
                write!(f, "easing {easing} overshoots without declaring bounce")
            },
            Self::DangerFill { scheme, ratio } => write!(
                f,
                "{scheme}: white on the danger fill is {ratio:.2}:1, needs {AA_TEXT}"
            ),
        }
    }
}

/// The outcome of `validate`: violations fail it, waived pairs do not.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub violations: Vec<Violation>,
    pub waived: Vec<Waived>,
}

impl Report {
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.violations.is_empty()
    }
}

#[must_use]
pub fn measure(scheme: &Scheme<ResolvedColor>, pair: ContrastPair) -> f64 {
    let base = scheme.get(Role::Surface(SurfaceRole::App)).srgb;
    let ground = scheme.get(pair.bg).srgb;
    let ground = if ground.is_opaque() {
        ground
    } else {
        ground.over(base)
    };
    contrast_ratio(scheme.get(pair.fg).srgb, ground)
}

// Why: the danger fill's pair is fixed: white text, the colour a
// destructive button's label is drawn in on every brand.
pub const DANGER_FILL_TEXT: Rgba = Rgba::opaque([255, 255, 255]);

#[must_use]
pub fn danger_fill_ratio(theme: &ResolvedTheme, scheme: SchemeName) -> Option<f64> {
    let fill = theme.danger_fill.as_ref()?.get(scheme).srgb;
    let base = theme
        .scheme(scheme)
        .get(Role::Surface(SurfaceRole::App))
        .srgb;
    let ground = if fill.is_opaque() {
        fill
    } else {
        fill.over(base)
    };
    Some(contrast_ratio(DANGER_FILL_TEXT, ground))
}

fn names(waiver: &Waiver, scheme: SchemeName, pair: &ContrastPair) -> bool {
    waiver.scheme == scheme && waiver.fg == pair.fg && waiver.bg == pair.bg
}

fn danger_fill_violations(theme: &ResolvedTheme, report: &mut Report) {
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        if let Some(ratio) = danger_fill_ratio(theme, scheme)
            && ratio < AA_TEXT
        {
            report
                .violations
                .push(Violation::DangerFill { scheme, ratio });
        }
    }
}

#[must_use]
pub fn validate(theme: &ResolvedTheme) -> Report {
    let pairs = contrast_pairs();
    let mut report = Report::default();
    let mut waivers: Vec<&Waiver> = Vec::new();
    for (name, easing) in &theme.motion.easings {
        if easing.overshoots() && !easing.declares_bounce() {
            report.violations.push(Violation::UndeclaredBounce {
                easing: name.clone(),
            });
        }
    }
    for waiver in &theme.waivers {
        let named =
            |w: &&Waiver| w.scheme == waiver.scheme && w.fg == waiver.fg && w.bg == waiver.bg;
        if waivers.iter().any(named) {
            report.violations.push(Violation::DuplicateWaiver {
                waiver: waiver.clone(),
            });
        } else {
            waivers.push(waiver);
        }
    }
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        let colors = theme.scheme(scheme);
        for pair in &pairs {
            let ratio = measure(colors, *pair);
            let threshold = pair.kind.threshold();
            if ratio >= threshold {
                continue;
            }
            let shortfall = Shortfall {
                scheme,
                pair: *pair,
                ratio,
                threshold,
            };
            match waivers.iter().find(|w| names(w, scheme, pair)) {
                Some(waiver) if ratio >= waiver.floor => report.waived.push(Waived {
                    shortfall,
                    floor: waiver.floor,
                }),
                Some(waiver) => report.violations.push(Violation::BrokenWaiver {
                    waiver: (*waiver).clone(),
                    shortfall,
                }),
                None => report.violations.push(Violation::Shortfall(shortfall)),
            }
        }
    }
    danger_fill_violations(theme, &mut report);
    for waiver in waivers {
        let rows: Vec<_> = pairs
            .iter()
            .filter(|pair| names(waiver, waiver.scheme, pair))
            .collect();
        let Some(first) = rows.first() else {
            report.violations.push(Violation::UnknownWaiver {
                waiver: waiver.clone(),
            });
            continue;
        };
        let ratio = measure(theme.scheme(waiver.scheme), **first);
        if rows.iter().all(|pair| ratio >= pair.kind.threshold()) {
            report.violations.push(Violation::StaleWaiver {
                waiver: waiver.clone(),
                ratio,
            });
        }
    }
    report
}
