//! A labelled push button on rune-kit's `Button`: four kinds, three sizes, and
//! a busy state that keeps the label, draws a spinner beside it and drops the
//! press until the work ends. Every kind has a visible shape on every
//! container and none draws an outline (native bar N5): secondary is a fill
//! that stands off the window ground and a card, ghost is text that fills on
//! hover and rings on keyboard focus, danger is white on a danger fill. Every
//! kind draws the one control radius.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, Icon, TextStyle, Transition, el, icon, row, text};
use systemprompt_ui_theme::rune_kit::{Button, ButtonVariant, ControlSize, State};

use crate::contrast::{self, ratio};
use crate::feedback::Tone;
use crate::indicators::{Spinner, SpinnerSize};
use crate::size_class::SizeClass;

/// How much a button stands out among its neighbours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonKind {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

/// The height class of a button or an icon button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    pub(crate) const fn control(self) -> ControlSize {
        match self {
            Self::Small => ControlSize::Small,
            Self::Medium => ControlSize::Regular,
            Self::Large => ControlSize::Large,
        }
    }
}

/// What a button shows. The caller owns it and the press handler; the
/// element is rebuilt from it on every frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonProps {
    key: String,
    label: String,
    kind: ButtonKind,
    size: ButtonSize,
    disabled: bool,
    busy: bool,
    glyph: Option<Glyph>,
    shown: State,
    default_action: bool,
    help: Option<String>,
    keys: Vec<String>,
}

/// A button's leading glyph, compared by identity: one static per glyph.
#[derive(Clone, Copy)]
pub struct Glyph(&'static Icon);

impl Glyph {
    pub(crate) const fn new(icon: &'static Icon) -> Self {
        Self(icon)
    }

    pub(crate) const fn icon(self) -> &'static Icon {
        self.0
    }
}

impl PartialEq for Glyph {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Glyph {}

impl std::fmt::Debug for Glyph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.name)
    }
}

impl ButtonProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::default(),
            size: ButtonSize::default(),
            disabled: false,
            busy: false,
            glyph: None,
            shown: State::Rest,
            default_action: false,
            help: None,
            keys: Vec::new(),
        }
    }

    // Why: the window's default button: Return presses it from anywhere in
    // the window unless the focused element takes Return itself. One a page.
    pub const fn default_action(mut self) -> Self {
        self.default_action = true;
        self
    }

    // Why: the name and the shortcut live in the tooltip, never inside the
    // control (N3); `keys` are read after the text and told to readers.
    pub fn tooltip<K: Into<String>>(
        mut self,
        text: impl Into<String>,
        keys: impl IntoIterator<Item = K>,
    ) -> Self {
        self.help = Some(text.into());
        self.keys = keys.into_iter().map(Into::into).collect();
        self
    }

    pub const fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    pub const fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    // Why: a leading glyph; a busy button draws its spinner in this slot.
    pub const fn glyph(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(Glyph(glyph));
        self
    }

    // Why: a gallery story forces hover, press or focus; live input drives
    // them otherwise.
    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(&self, tokens: &Tokens, on_press: impl Fn(&mut S) + 'static) -> El {
        let kit = &tokens.kit;
        // Why: the dim is drawn here rather than by the kit, which lands its
        // dim at once as a static layer while the fill springs, so a button
        // turning from disabled to enabled (Send as a draft appears) steps
        // out and back. Here the dim and the fill move on the control token,
        // and one state cross-fades into the other.
        let mut button = kit_button(tokens, self.kind, self.label.clone())
            .control_size(self.size.control())
            .state(self.shown);
        if self.busy || self.glyph.is_some() {
            button = button.label_with(label_row(tokens, self));
        }
        if !self.busy && !self.disabled {
            button = button.on_press(on_press);
        }
        let dim = if self.disabled { DISABLED_OPACITY } else { 1.0 };
        let el = skin(tokens, self.kind, button.build(kit))
            .key(self.key.clone())
            .busy(self.busy)
            .disabled(self.disabled)
            .opacity(dim)
            .opacity_motion(tokens.motion.control);
        // Why: a story's forced focus draws the kit's outline; it takes the
        // one ring's colour, as live keyboard focus does below.
        let el = if self.shown == State::Focus {
            let f = crate::focus::width(tokens);
            el.outline(f, crate::focus::offset(tokens), crate::focus::color(tokens))
        } else {
            el
        };
        let el = match &self.help {
            Some(help) if self.keys.is_empty() => el.help(help.clone()),
            Some(help) => el
                .help(help.clone())
                .help_keys(self.keys.clone())
                .shortcut_hint(self.keys.join("+")),
            None => el,
        };
        if self.disabled || self.busy {
            return el;
        }
        let el = if self.default_action {
            el.default_button()
        } else {
            el
        };
        crate::focus::ring(tokens, el)
    }
}

// Why: at Regular and Wide an action is as wide as its label, as in a
// native dialog; at Compact it spans the page as a touch target.
#[must_use]
pub fn fit(size: SizeClass, el: El) -> El {
    if size.is_compact() { el.w_full() } else { el }
}

type LabelFn = Box<dyn FnOnce(TextStyle, Color) -> El>;

// Why: The label as a row: the leading glyph's slot, then the words. Busy,
// the slot holds the spinner in place of the glyph; a button with no glyph
// keeps its words and lays the spinner over them, so the width never moves.
fn label_row(t: &Tokens, props: &ButtonProps) -> LabelFn {
    let label = props.label.clone();
    let own = ink(t, props.kind);
    let side = t.icons.sm;
    let gap = t.layout.space.xs;
    let busy = props.busy;
    let glyph = props.glyph;
    let none = Some(t.layout.space.none);
    let spinner = Spinner::new()
        .size(SpinnerSize::Small)
        .ink(own.unwrap_or_else(|| label_ink(t, props.kind)))
        .build(t)
        .key("spinner");
    Box::new(move |font, kit_ink| {
        let ink = own.unwrap_or(kit_ink);
        let words = text(label).font(font).color(ink);
        let mut row = row()
            .key("busy-label")
            .transition(Transition::opacity())
            .gap(gap)
            .center_y();
        match (glyph, busy) {
            (Some(glyph), false) => {
                row = row.child(icon(glyph.0, side).key("glyph").color(ink).a11y_hidden());
            },
            (Some(_), true) => {
                row = row.child(el().size(side, side).center().child(spinner));
            },
            (None, true) => {
                let over = el().pin(none, none, none, none).center().child(spinner);
                return row.child(words.opacity(HIDDEN)).child(over);
            },
            (None, false) => {},
        }
        row.child(words)
    })
}

// Why: the ink the kit sets on a kind's label: the contrast text on the
// accent fill, the base text on the neutral and ghost kinds.
fn label_ink(t: &Tokens, kind: ButtonKind) -> Color {
    match kind {
        ButtonKind::Primary => Tone::Accent.colors(t).on_solid,
        ButtonKind::Danger => t.kit.c.white,
        ButtonKind::Secondary | ButtonKind::Ghost => t.kit.c.text_base,
    }
}

// Why: words under a busy spinner keep their width but are not drawn.
const HIDDEN: f32 = 0.0;

const fn variant(kind: ButtonKind) -> ButtonVariant {
    match kind {
        ButtonKind::Primary => ButtonVariant::Submit,
        ButtonKind::Secondary | ButtonKind::Danger => ButtonVariant::Neutral,
        ButtonKind::Ghost => ButtonVariant::Ghost,
    }
}

// Why: the label ink a kind sets over the kit's: white on the danger fill.
fn ink(t: &Tokens, kind: ButtonKind) -> Option<Color> {
    (kind == ButtonKind::Danger).then_some(t.kit.c.white)
}

// Why: rune-kit's button for `kind`, its label in the kind's own ink.
pub(crate) fn kit_button(t: &Tokens, kind: ButtonKind, label: String) -> Button {
    let button = Button::new(label.clone()).variant(variant(kind));
    match ink(t, kind) {
        Some(ink) => button.label_with(move |font, _| text(label).font(font).color(ink)),
        None => button,
    }
}

// Why: Gives a built kit button its kind's shape. rune-kit's neutral fill is
// the container's own colour and its outline ring is under 1.2 to 1, so a
// secondary button would read as bare text on a card or a dialog.
pub(crate) fn skin(t: &Tokens, kind: ButtonKind, el: El) -> El {
    let c = &t.kit.c;
    match kind {
        // Why: no kind draws a border, so a button turning from one kind to
        // another cross-fades fill and ink on one token and nothing appears.
        ButtonKind::Primary => el,
        ButtonKind::Secondary => el.fill(secondary_fill(t)),
        ButtonKind::Ghost => el.hover(c.pressed).focus_fill(c.hover),
        ButtonKind::Danger => el.fill(danger_fill(t)),
    }
}

// Why: The fill of a secondary button: the first raised layer that stands
// off both grounds a control sits on, the window (`page`) and a card
// (`layer_01`), since it has no outline to separate it.
#[must_use]
pub fn secondary_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |fill: Color| ratio(fill, c.page).min(ratio(fill, c.layer_01));
    let candidates = [c.layer_02, c.layer_03, c.layer_04];
    candidates
        .into_iter()
        .find(|fill| weakest(*fill) >= SEPARATE)
        .or_else(|| {
            candidates
                .into_iter()
                .max_by(|a, b| weakest(*a).total_cmp(&weakest(*b)))
        })
        .unwrap_or(c.layer_02)
}

// Why: The fill white text sits on in a danger button, at AA: the theme's
// danger mark when white reads on it, else its danger text colour, else the
// mark deepened toward black (a theme with no dark danger fill, the dark
// scheme here; listed in the hand-off for the theme crate).
#[must_use]
pub fn danger_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let solid = Tone::Danger.colors(t).solid;
    let fill = contrast::first_reaching(&[solid, c.danger.fg], c.white, contrast::TEXT);
    contrast::deepen(fill, c.white, c.black, contrast::TEXT)
}

// Why: the dim a disabled button takes, the kit's own for a neutral button.
const DISABLED_OPACITY: f32 = 0.5;

// Why: the least luminance ratio at which two flat fills read as two
// surfaces side by side.
const SEPARATE: f32 = 1.1;
