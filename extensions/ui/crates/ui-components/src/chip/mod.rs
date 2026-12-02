//! The one chip: a soft box in the control radius with a short label in a tone,
//! for a status (Not synced, Conflict, Allow, Deny), a filter (All, Decisions)
//! or a count.
//!
//! It replaces the badge variants, square status boxes and filter pills: every
//! chip has the same shape, the same insets and the same type, so a status and
//! a filter read as one family.
//!
//! Selected, a chip fills with its tone's subtle colour; the accent fill is
//! the one primary action's alone, so no chip ever takes it. The label never
//! touches the border: the horizontal inset is at least half the pill's
//! height, the run of its rounded end. Pressable on a phone, the chip's hit
//! area is the theme's minimum target however small the pill draws.

use crate::feedback::Tone;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, TextStyle, icon, row, text};
use crate::typography::TextRole;

/// A chip's colour family. `AccentSubtle` is the brand's tint, never its
/// solid fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChipTone {
    #[default]
    Neutral,
    AccentSubtle,
    Success,
    Warning,
    Danger,
    Info,
}

impl ChipTone {
    pub const ALL: [Self; 6] = [
        Self::Neutral,
        Self::AccentSubtle,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
    ];

    const fn tone(self) -> Tone {
        match self {
            Self::Neutral => Tone::Neutral,
            Self::AccentSubtle => Tone::Accent,
            Self::Success => Tone::Success,
            Self::Warning => Tone::Warning,
            Self::Danger => Tone::Danger,
            Self::Info => Tone::Info,
        }
    }
}

/// The chip's two heights: small in a dense row, medium as a filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChipSize {
    #[default]
    Sm,
    Md,
}

impl ChipSize {
    // Why: The pill's drawn height: a dense row less the space scale's
    // second step for a small chip, so it sits inside a row without raising
    // it, and a dense row's height for a medium one.
    #[must_use]
    pub const fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.layout.row - t.layout.space.xs,
            Self::Md => t.layout.row,
        }
    }

    // Why: the label's inset from each end: half the height, the length of
    // the rounded end, so no glyph sits under the curve.
    #[must_use]
    pub fn inset(self, t: &Tokens) -> f32 {
        self.height(t) / 2.0
    }
}

type Attach = Box<dyn FnOnce(El) -> El>;

/// A chip. Built static unless it has a press handler.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Chip {
    key: String,
    label: String,
    tone: ChipTone,
    size: ChipSize,
    glyph: Option<&'static Icon>,
    count: Option<u32>,
    selected: bool,
    glyph_only: bool,
    quiet: bool,
    class: SizeClass,
    press: Option<Attach>,
}

impl Chip {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tone: ChipTone::Neutral,
            size: ChipSize::Sm,
            glyph: None,
            count: None,
            selected: false,
            glyph_only: false,
            quiet: false,
            class: SizeClass::Regular,
            press: None,
        }
    }

    #[must_use]
    pub const fn tone(mut self, tone: ChipTone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub const fn size(mut self, size: ChipSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn glyph(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    #[must_use]
    pub const fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    // Why: a chip in a crowded row draws its glyph alone; the label still
    // names it to a reader. Without a glyph the label is drawn.
    #[must_use]
    pub const fn glyph_only(mut self, glyph_only: bool) -> Self {
        self.glyph_only = glyph_only;
        self
    }

    // Why: a tab in a strip on the glass (the pane's layers in the header):
    // unchosen it is a ghost, no fill and its ink in the secondary text
    // colour, and only the hover fills it; chosen it takes the selection
    // tint as any chosen chip does.
    #[must_use]
    pub const fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El| e.on_press(f)));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let tone = self.tone.tone().colors(t);
        let pressable = self.press.is_some();
        // Why: a status chip always wears its tone; a filter chip is quiet
        // until it is chosen, then takes the tone's subtle fill.
        let filled = !pressable || self.selected;
        // Why: a fill and no outline (native bar N5); an unchosen filter chip
        // takes the secondary button's fill, the subtle control fill over the
        // material, so it still reads off its row without a white box.
        // Why: a chosen filter stands off an unchosen one by the shared
        // selection tint, never the accent fill.
        let (fill, ink) = if pressable && self.selected {
            (Some(t.colors.interaction_selected), tone.fg)
        } else if filled {
            (Some(tone.bg), tone.fg)
        } else if self.quiet {
            (None, k.c.text_muted)
        } else {
            (Some(crate::button::control_fill(t)), k.c.text_base)
        };
        let height = self.size.height(t);
        let font = match self.size {
            ChipSize::Sm => TextRole::Caption,
            ChipSize::Md => TextRole::Meta,
        }
        .style(t, self.class);
        let name = match self.count {
            Some(n) => format!("{}, {n}", self.label),
            None => self.label.clone(),
        };
        let mut pill = row()
            .key("pill")
            .h(height)
            .px(self.size.inset(t))
            .gap(s.xxs)
            .center_y()
            .radius(t.layout.control_radius)
            .a11y_hidden();
        if let Some(fill) = fill {
            pill = pill.fill(fill);
        }
        // Why: a pressable chip is a control and keeps the control radius; a
        // static status mark is a label of state and stays a pill.
        if !pressable {
            pill = pill.radius(t.layout.radius_full);
        }
        if let Some(glyph) = self.glyph {
            pill = pill.child(icon(glyph, t.icons.sm).color(ink));
        }
        if !(self.glyph_only && self.glyph.is_some()) {
            pill = pill.child(text(self.label).key("label").font(font).color(ink));
        }
        if let Some(n) = self.count {
            let strong = TextStyle {
                weight: t.headings.title.weight,
                ..font
            };
            pill = pill.child(text(n.to_string()).key("count").font(strong).color(ink));
        }
        let Some(press) = self.press else {
            return row().key(self.key).role("text").label(name).child(pill);
        };
        // Why: the hit area grows to the size class's target around the pill,
        // which keeps its drawn height.
        let target = self.class.hit_target(t).max(height);
        let root = row()
            .key(self.key)
            .role("button")
            .label(name)
            .checked(self.selected)
            .min_h(target)
            .center_y()
            .focusable(true)
            .focus_ring_radius(t.layout.control_radius)
            .child(pill);
        press(crate::focus::ring(t, k.interactive(root)))
    }
}
