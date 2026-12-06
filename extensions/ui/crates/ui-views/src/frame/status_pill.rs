//! The sidebar foot's one status pill, the release track's tag and the fit
//! of the foot's parts as the sidebar narrows.
//!
//! The pill says the single most important thing, in this order: an account
//! that needs attention; a staged update that can be installed; an update
//! downloading; signed in. Anything else stays an icon. The rule, the
//! compact label, the fold and the title tag are pure, so the host and the
//! tests read the same answer the view draws.

use crate::frame::strings::foot::FootWords;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::SizeClass;

pub const PILL_KEY: &str = "status-pill";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillTone {
    Neutral,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillKind {
    Account,
    Install,
    Downloading,
    Connected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillAction {
    Install,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateItem<'a> {
    Staged { busy: bool, runnable: bool },
    Downloading { label: &'a str },
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PillInputs<'a> {
    pub account: Option<(PillTone, &'a str)>,
    pub update: Option<UpdateItem<'a>>,
    pub signed_in: bool,
    pub healthy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pill {
    pub kind: PillKind,
    pub tone: PillTone,
    pub label: String,
    pub compact: Option<String>,
    pub busy: bool,
    pub action: Option<PillAction>,
}

#[must_use]
pub fn status_pill(inputs: &PillInputs<'_>, locale: Locale) -> Option<Pill> {
    let pill = |kind, tone, label: String| Pill {
        kind,
        tone,
        label,
        compact: None,
        busy: false,
        action: None,
    };
    if let Some((tone @ (PillTone::Danger | PillTone::Warning), label)) = inputs.account {
        return Some(pill(PillKind::Account, tone, label.to_owned()));
    }
    match inputs.update {
        Some(UpdateItem::Staged {
            busy: false,
            runnable: true,
        }) => {
            let words = FootWords::Install.text(locale).to_owned();
            return Some(Pill {
                action: Some(PillAction::Install),
                ..pill(PillKind::Install, PillTone::Neutral, words)
            });
        },
        Some(UpdateItem::Downloading { label }) => {
            let words = FootWords::Downloading.text(locale).to_owned();
            return Some(Pill {
                busy: true,
                compact: compact(label),
                ..pill(PillKind::Downloading, PillTone::Neutral, words)
            });
        },
        _ => {},
    }
    inputs.signed_in.then(|| {
        let tone = if inputs.healthy {
            PillTone::Success
        } else {
            PillTone::Neutral
        };
        pill(
            PillKind::Connected,
            tone,
            FootWords::Connected.text(locale).to_owned(),
        )
    })
}

// Why: DynWork's /(\d+(?:\.\d+)+(?:-[\w.]+)?)(?:\s*·\s*(\d+\s?%))?/ by
// hand: the first dotted version (with any pre-release suffix) and, after a
// middle dot, its percentage, as "version · NN%".
#[must_use]
pub fn compact(label: &str) -> Option<String> {
    let chars: Vec<char> = label.chars().collect();
    (0..chars.len()).find_map(|start| version_at(&chars, start))
}

fn digits(chars: &[char], at: usize) -> usize {
    chars[at..]
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .count()
}

fn version_at(chars: &[char], start: usize) -> Option<String> {
    if start > 0 && chars[start - 1].is_ascii_digit() {
        return None;
    }
    let mut end = start + digits(chars, start);
    if end == start {
        return None;
    }
    let mut parts = 0;
    while chars.get(end) == Some(&'.') && digits(chars, end + 1) > 0 {
        end += 1 + digits(chars, end + 1);
        parts += 1;
    }
    if parts == 0 {
        return None;
    }
    let word = |c: &char| c.is_alphanumeric() || *c == '_' || *c == '.';
    if chars.get(end) == Some(&'-') && chars.get(end + 1).is_some_and(word) {
        end += 1 + chars[end + 1..].iter().take_while(|c| word(c)).count();
    }
    let version: String = chars[start..end].iter().collect();
    Some(percent_after(chars, end).map_or_else(|| version.clone(), |p| format!("{version} · {p}")))
}

fn percent_after(chars: &[char], from: usize) -> Option<String> {
    let skip = |at: usize| at + chars[at..].iter().take_while(|c| c.is_whitespace()).count();
    let mut at = skip(from);
    if chars.get(at) != Some(&'·') {
        return None;
    }
    at = skip(at + 1);
    let n = digits(chars, at);
    if n == 0 {
        return None;
    }
    let mut end = at + n;
    if chars.get(end) == Some(&' ') {
        end += 1;
    }
    (chars.get(end) == Some(&'%')).then(|| chars[at..=end].iter().collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillFit {
    Full,
    Compact,
    Icon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FootFit {
    pub wordmark: bool,
    pub channel: bool,
    pub pill: PillFit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootWidths {
    pub wordmark: f32,
    pub channel: f32,
    pub pill: f32,
    pub compact: f32,
    pub icon: f32,
    pub gap: f32,
}

impl FootWidths {
    fn of(&self, fit: FootFit) -> f32 {
        let pill = match fit.pill {
            PillFit::Full => self.pill,
            PillFit::Compact => self.compact,
            PillFit::Icon => self.icon,
        };
        let parts = [
            (fit.wordmark, self.wordmark),
            (fit.channel, self.channel),
            (true, pill),
        ];
        let shown = parts.iter().filter(|(on, w)| *on && *w > 0.0);
        let (n, sum) = shown.fold((0.0f32, 0.0f32), |(n, s), (_, w)| (n + 1.0, s + w));
        self.gap.mul_add((n - 1.0).max(0.0), sum)
    }
}

// Why: the parts fold in DynWork's order as the sidebar narrows: the
// wordmark, then the channel label, then the pill to its compact label,
// then to its icon. Widths are measured text and tokens from the caller.
#[must_use]
pub fn fit_foot(available: f32, widths: &FootWidths) -> FootFit {
    let steps = [
        FootFit {
            wordmark: true,
            channel: true,
            pill: PillFit::Full,
        },
        FootFit {
            wordmark: false,
            channel: true,
            pill: PillFit::Full,
        },
        FootFit {
            wordmark: false,
            channel: false,
            pill: PillFit::Full,
        },
        FootFit {
            wordmark: false,
            channel: false,
            pill: PillFit::Compact,
        },
    ];
    steps
        .into_iter()
        .find(|fit| widths.of(*fit) <= available)
        .unwrap_or(FootFit {
            wordmark: false,
            channel: false,
            pill: PillFit::Icon,
        })
}

// Why: the list above the foot fades over the space scale's large step,
// a layout token in place of DynWork's 32 px.
#[must_use]
pub const fn foot_fade(t: &Tokens) -> f32 {
    t.layout.space.xl
}

pub(crate) const fn chip_tone(tone: PillTone) -> ChipTone {
    match tone {
        PillTone::Neutral => ChipTone::Neutral,
        PillTone::Success => ChipTone::Success,
        PillTone::Warning => ChipTone::Warning,
        PillTone::Danger => ChipTone::Danger,
    }
}

#[must_use]
pub fn pill_view(t: &Tokens, pill: &Pill, fit: PillFit, size: SizeClass) -> El {
    let chip = Chip::new(PILL_KEY.to_owned(), fit_words(pill, fit))
        .tone(chip_tone(pill.tone))
        .size_class(size);
    chip.build(t).role("status").label(pill.label.clone())
}

fn fit_words(pill: &Pill, fit: PillFit) -> String {
    match fit {
        PillFit::Compact | PillFit::Icon => {
            pill.compact.clone().unwrap_or_else(|| pill.label.clone())
        },
        PillFit::Full => pill.label.clone(),
    }
}

// Why: a pill that does something (an account to see to, a staged update
// to install) is a pressable, focusable chip named by its full label.
#[must_use]
pub fn pill_button<S: 'static>(
    t: &Tokens,
    pill: &Pill,
    (fit, size): (PillFit, SizeClass),
    press: fn(&mut S),
) -> El {
    Chip::new(PILL_KEY.to_owned(), fit_words(pill, fit))
        .tone(chip_tone(pill.tone))
        .size_class(size)
        .command(true)
        .on_press(press)
        .build(t)
        .label(pill.label.clone())
}
