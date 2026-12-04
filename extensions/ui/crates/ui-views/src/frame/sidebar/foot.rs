//! The sidebar's foot: the destinations the caller admits, in its order,
//! under a hairline, each an icon and its name (a dot in the rows'
//! trailing slot marks one with something waiting), and under them the
//! account row: the instance's control and its name (the sync state is the
//! header row's). At
//! Compact the destinations are one row of icons, so on a phone's height
//! the foot takes two lines and the list keeps the rest.

use crate::frame::strings::FrameWords;
use systemprompt_screens::brain::Availability;
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::titlebar_controls::control_width;
use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings};
use super::{leaf_inset, nav};

/// One place the sidebar's foot opens:
///
/// Approvals, Inbox, Schedules, Drive, Brain or Settings in the product's
/// order. The caller lists every destination the build has a screen for.
/// `count` is what waits there (pending approvals, unread messages): a dot in
/// the row and a figure in its name and tooltip, never in chrome. `unavailable`
/// is why the instance does not admit it ([`admission_reason`],
/// [`availability_reason`]): the row stays, muted and not pressable, and says
/// why in its tooltip and description.
#[derive(Debug, Clone)]
pub struct Destination {
    pub id: String,
    pub label: String,
    pub icon: &'static Icon,
    pub count: Option<u64>,
    pub selected: bool,
    pub unavailable: Option<String>,
}

// Why: Why an extension destination (Drive, Brain, Governance) is not open
// here, from the instance's statement in a `DestinationsModel` entry;
// `None` when it is admitted or the instance has said nothing, which
// keeps the destination enabled.
#[must_use]
pub fn admission_reason(admission: DestinationAdmission) -> Option<String> {
    admission_reason_in(admission, Locale::En)
}

// Why: as [`admission_reason`], in the person's language.
#[must_use]
pub fn admission_reason_in(admission: DestinationAdmission, locale: Locale) -> Option<String> {
    let why = match admission {
        DestinationAdmission::Admitted | DestinationAdmission::Unstated => return None,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld) => {
            FrameWords::NoHarness.text(locale)
        },
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted) => {
            FrameWords::NoExtension.text(locale)
        },
    };
    Some(why.to_owned())
}

// Why: Why the Brain is not open here, from its availability; `None` while it
// is ready or still being checked.
#[must_use]
pub fn availability_reason(availability: Availability) -> Option<String> {
    availability_reason_in(availability, Locale::En)
}

// Why: as [`availability_reason`], in the person's language.
#[must_use]
pub fn availability_reason_in(availability: Availability, locale: Locale) -> Option<String> {
    let why = match availability {
        Availability::Ready | Availability::Checking => return None,
        Availability::Detached => FrameWords::NotConnected.text(locale),
        Availability::Withheld => FrameWords::NotGranted.text(locale),
        Availability::Disabled => FrameWords::TurnedOff.text(locale),
    };
    Some(why.to_owned())
}

pub(super) fn foot<S: 'static>(
    t: &Tokens,
    destinations: &[Destination],
    account: Option<El>,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let s = &t.layout.space;
    let list = if size.is_compact() {
        row().justify_between()
    } else {
        col()
    };
    let list = list
        .key("destinations")
        .role("list")
        .label(FrameWords::Destinations.text(locale))
        .w_full()
        .px(s.xs)
        .focus_group()
        .children(
            destinations
                .iter()
                .map(|d| destination(t, d, size, send, locale)),
        );
    // Why: the list and the foot sit on one material; a hairline in the
    // muted border ink, inset to the rows, parts them with the small step
    // either side, so at a short window the last session never sits on the
    // first destination.
    let mut foot = col()
        .key("sidebar-foot")
        .w_full()
        .pt(s.xs)
        .pb(s.xs)
        .gap(s.xxs)
        .child(nav::rule(t))
        .child(list.pt(s.xs));
    if let Some(account) = account {
        foot = foot.child(account.pl(account_inset(t, size)).pr(s.xs));
    }
    foot
}

const CENTRE: f32 = 0.5;

// Why: the account row leads with a sized control whose glyph sits at its
// centre, so the row is set in until that glyph's centre
// meets the destinations' glyphs above it; at Compact the destinations are
// one row of tiles and the row keeps the list's own inset.
fn account_inset(t: &Tokens, size: SizeClass) -> f32 {
    let s = &t.layout.space;
    if size.is_compact() {
        return s.xs;
    }
    let lead = (control_width(t, size) - t.icons.md) * CENTRE;
    (leaf_inset(t) - lead).max(s.none)
}

pub(crate) fn destination<S: 'static>(
    t: &Tokens,
    d: &Destination,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = d.id.clone();
    let off = d.unavailable.as_deref();
    let waiting = d.count.filter(|n| *n > 0 && off.is_none());
    let name = waiting.map_or_else(|| d.label.clone(), |n| strings::count(locale, &d.label, n));
    let selected = d.selected && off.is_none();
    let (ink, glyph) = match off {
        Some(_) => (k.c.text_faint, k.c.text_faint),
        None => (k.c.text_base, nav::glyph_ink(t, selected)),
    };
    let tip = off.map_or_else(
        || name.clone(),
        |why| strings::fact_line(locale, &d.label, why),
    );
    let item = row()
        .key(format!("destination-{}", d.id))
        .role("link")
        .label(name)
        .help(tip)
        .min_h(row_height(t, size))
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(icon(d.icon, t.icons.md).color(glyph).a11y_hidden());
    // Why: at Compact the tile is a square touch target holding the icon,
    // and the name is the link's and the tooltip's.
    let mut item = if size.is_compact() {
        item.min_w(hit_target(t, size)).px(s.sm).center()
    } else {
        item.w_full().pl(leaf_inset(t) - s.xs).pr(s.xs).child(
            text(d.label.clone())
                .key("label")
                .font(TextRole::Body.style(t, size))
                .color(ink)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
    };
    // Why: an unadmitted destination is present and says why (native bar
    // N11), but takes no press, no selection and no hover.
    if let Some(why) = off {
        return item.description(why.to_owned()).disabled(true);
    }
    item = nav::ground(t, item.focus_selected(selected), selected);
    if waiting.is_some() {
        // Why: on the list the dot takes the rows' one trailing slot, so the
        // dots line up; on the compact tile it sits beside the icon.
        item = item.child(if size.is_compact() {
            el().key("waiting")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_accent)
                .a11y_hidden()
        } else {
            nav::trailing_dot(t, "waiting", k.c.icon_accent)
        });
    }
    nav::live(t, item)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenDestination(id.clone())))
}
