//! A modal dialog on the overlay surface: title, description, body and footer
//! actions.
//!
//! Rune's modal stack traps focus while it is open, closes it on Escape and
//! returns focus to where it was; whether it is open is the caller's. The panel
//! hugs its content on the space scale. A destructive confirm is a filled
//! danger button and focus opens on Cancel; any other dialog opens on its
//! primary action.

use crate::motion;
use crate::size_class::SizeClass;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row, text};
use crate::theme::rune_kit::{ControlSize, IconButton, IconButtonVariant};
use crate::typography::TextRole;

mod action;

pub use action::{ActionKind, DialogAction};

type Attach<T> = Box<dyn FnOnce(T) -> T>;
type Dismiss = Box<dyn FnOnce(El, bool) -> El>;

// Why: the panel's widest measure, in body-text ems: about sixty
// characters a line, the measure a confirmation reads in.
const MEASURE: f32 = 34.0;

crate::opaque_debug!(Dialog);

/// Everything a dialog shows. Its content mounts in the overlay layer the
/// caller passes to [`crate::theme::rune_kit::root`].
pub struct Dialog {
    key: String,
    title: String,
    description: Option<String>,
    open: bool,
    body: Vec<El>,
    actions: Vec<DialogAction>,
    close_label: Option<String>,
    close_disabled: bool,
    click_outside: bool,
    size: SizeClass,
    dismiss: Option<(Dismiss, Attach<El>)>,
}

impl Dialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            open: false,
            body: Vec::new(),
            actions: Vec::new(),
            close_label: None,
            close_disabled: false,
            click_outside: true,
            size: SizeClass::Regular,
            dismiss: None,
        }
    }

    // Why: at Compact the actions and the close control are pressed by a
    // finger, so each is at least the touch target.
    #[must_use]
    pub const fn size_class(mut self, size: SizeClass) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub fn action(mut self, action: DialogAction) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn close_disabled(mut self, disabled: bool) -> Self {
        self.close_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn click_outside(mut self, close: bool) -> Self {
        self.click_outside = close;
        self
    }

    // Why: Escape, the close button and (with `click_outside`) a press on the
    // scrim all call `f`. Without it the dialog closes only from its own
    // actions.
    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        let button = f.clone();
        let modal: Dismiss = Box::new(move |panel: El, outside| panel.modal(outside, f));
        let press: Attach<El> = Box::new(move |b: El| b.on_press(button));
        self.dismiss = Some((modal, press));
        self
    }

    pub fn build(mut self, t: &Tokens, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        let k = &t.kit;
        let s = &t.layout.space;
        let width = k.ty.ui.size * MEASURE;
        let (modal, press) = match self.dismiss.take() {
            Some((modal, press)) => (Some(modal), Some(press)),
            None => (None, None),
        };
        let mut panel = col()
            .key(format!("{}-dialog", self.key))
            .role("dialog")
            .label(self.title.clone())
            .description(self.description.clone().unwrap_or_default())
            .w_full()
            .max_w(width)
            .shrink()
            .min_h(s.none)
            .padding(s.lg)
            .gap(s.md)
            .fill(surface::fill(t, Elevation::Overlay))
            .child(header(t, &self, press));
        if !self.body.is_empty() {
            let body = std::mem::take(&mut self.body);
            panel = panel.child(col().key("body").w_full().gap(s.xs).children(body));
        }
        if !self.actions.is_empty() {
            panel = panel.child(footer(t, std::mem::take(&mut self.actions), self.size));
        }
        let panel = shape(t, panel);
        let panel = match (modal, self.close_disabled) {
            (Some(modal), false) => modal(panel, self.click_outside),
            _ => panel.modal_trap(),
        };
        let scrim = el()
            .key(format!("{}-scrim", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .fill(k.c.scrim)
            .a11y_hidden();
        layer.push(motion::overlay(t, scrim));
        let centre = col()
            .key(format!("{}-layer", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .padding(s.md)
            .center()
            .child(motion::still(panel));
        layer.push(motion::dialog(t, centre));
    }
}

// Why: an overlay panel (a dialog, the palette, a toast) is the one quiet
// surface: the small radius, a hairline edge and the overlay shadow. The
// notched corner is the brand mark's alone (N5).
// Why: a dialog, the palette and a toast are transient surfaces: Fluent's
// Acrylic, the overlay radius and the overlay shadow (surface::material).
pub(crate) fn shape(t: &Tokens, el: El) -> El {
    surface::material(t, el, surface::Material::Dialog)
}

fn header(t: &Tokens, d: &Dialog, press: Option<Attach<El>>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let title = text(d.title.clone())
        .key("title")
        // Why: a dialog's title is the page title role, which sits above
        // every class's floor, so the size class leaves it unchanged.
        .font(TextRole::PageTitle.style(t, SizeClass::Regular))
        .color(k.c.text_base)
        .wrap()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .a11y_hidden();
    // Why: the header bar holds the title and the close button only; the
    // description is copy under it at the full width, not part of the bar.
    let mut head = row()
        .key("header")
        .w_full()
        .gap(s.sm)
        .items_start()
        .child(title);
    if let Some(press) = press {
        let label = d
            .close_label
            .clone()
            .filter(|l| !l.trim().is_empty())
            .unwrap_or_else(|| crate::theme::rune::labels::label(crate::theme::rune::Label::Close));
        let close = IconButton::new(k.glyph.close)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .label(label)
            .disabled(d.close_disabled)
            .build(k)
            .key("close");
        let close = finger(t, d.size, close, true);
        head = head.child(if d.close_disabled {
            close
        } else {
            press(close)
        });
    }
    let block = col().key("head").w_full().gap(s.xxs).child(head);
    match &d.description {
        Some(description) => block.child(
            text(description.clone())
                .key("description")
                .font(TextRole::Body.style(t, SizeClass::Regular))
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .a11y_hidden(),
        ),
        None => block,
    }
}

// Why: A destructive dialog opens on its first non-destructive action (the
// Cancel) so Return never confirms by accident; any other opens on its
// primary action.
fn finger(t: &Tokens, size: SizeClass, el: El, square: bool) -> El {
    if !size.is_compact() {
        return el;
    }
    let hit = size.hit_target(t);
    let el = el.min_h(hit);
    if square { el.min_w(hit) } else { el }
}

fn footer(t: &Tokens, actions: Vec<DialogAction>, size: SizeClass) -> El {
    let destructive = actions.iter().any(|a| a.kind == ActionKind::Danger);
    let target = if destructive {
        actions.iter().position(|a| a.kind != ActionKind::Danger)
    } else {
        actions.iter().position(|a| a.kind == ActionKind::Primary)
    };
    row()
        .key("actions")
        .w_full()
        .gap(t.layout.space.xs)
        .justify_end()
        .children(
            actions
                .into_iter()
                .enumerate()
                .map(|(i, a)| finger(t, size, a.build(t, Some(i) == target), false)),
        )
}
