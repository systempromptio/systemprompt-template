//! A destination's view shell: its one header (the title in the accent
//! display role, an optional details button at the trailing edge) and its
//! sub-navigation under it. At Regular and Wide the sub-navigation is a
//! segmented row and the details open in a trailing drawer; at Compact the
//! sub-navigation is a select and the details rise as a bottom sheet. Either
//! closes on Escape or a tap outside, and focus returns to the details
//! button. The destination's body follows the shell at the full width of
//! the column.

use super::words::ShellWords;
use super::{Drawer, DrawerSide, DrawerState, Sheet};
use crate::button::{ButtonKind, ButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::select::{SelectEvents, SelectProps};
use crate::size_class::{DetailsAt, SizeClass, SubNav};
use crate::tabs::segmented::SegmentedProps;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row, text};
use crate::typography::TextRole;

crate::opaque_debug!(ShellNav<S>; S);

pub struct ShellNav<S> {
    pub options: Vec<String>,
    pub current: usize,
    // Why: whether the select's listbox is open, at Compact only.
    pub open: bool,
    pub choose: fn(&mut S, usize),
    pub toggle: fn(&mut S, bool),
}

crate::opaque_debug!(ShellDetails<S>; S);

pub struct ShellDetails<S> {
    pub state: DrawerState,
    pub access: fn(&mut S) -> &mut DrawerState,
    pub children: Vec<El>,
}

crate::opaque_debug!(ViewShell<S>; S);

pub struct ViewShell<S> {
    pub key: String,
    pub title: String,
    pub size: SizeClass,
    pub locale: Locale,
    pub window: (f32, f32),
    pub reduced: bool,
    pub nav: Option<ShellNav<S>>,
    pub details: Option<ShellDetails<S>>,
}

pub const TITLE: &str = "-title";
pub const NAV: &str = "-nav";
pub const DETAILS_BUTTON: &str = "-details-button";
pub const DETAILS: &str = "-details";

impl<S: 'static> ViewShell<S> {
    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) -> El {
        let s = &t.layout.space;
        let key = self.key;
        let size = self.size;
        let locale = self.locale;
        let title = text(self.title.clone())
            .key(format!("{key}{TITLE}"))
            .role("heading")
            .level(1)
            .label(self.title.clone())
            .font(TextRole::PageTitle.style(t, size))
            .color(t.kit.c.text_accent)
            .shrink()
            .min_w(s.none)
            .truncate()
            .help_when_truncated(&self.title);
        let mut head = row()
            .key(format!("{key}-header"))
            .w_full()
            .gap(s.sm)
            .center_y()
            .child(title)
            .child(el().key("rest").grow(1.0));
        if let Some(details) = self.details {
            let button = format!("{key}{DETAILS_BUTTON}");
            let access = details.access;
            head = head.child(
                ButtonProps::new(button.clone(), ShellWords::ShowDetails.text(locale))
                    .kind(ButtonKind::Secondary)
                    .view(t, move |st: &mut S| access(st).open()),
            );
            let label = ShellWords::Details.text(locale);
            let panel = format!("{key}{DETAILS}");
            match size.details_at() {
                DetailsAt::Sheet => Sheet::new(panel, label)
                    .bind(access)
                    .opener(button)
                    .reduced_motion(self.reduced)
                    .children(details.children)
                    .build(t, &details.state, self.window.1, layer),
                DetailsAt::Drawer => {
                    let mut drawer = Drawer::new(panel, label)
                        .side(DrawerSide::Trailing)
                        .bind(access)
                        .opener(button)
                        .reduced_motion(self.reduced)
                        .at_size(size, self.window.0);
                    for child in details.children {
                        drawer = drawer.child(child);
                    }
                    drawer.build(t, &details.state, layer);
                },
            }
        }
        let mut shell = col()
            .key(format!("{key}-shell"))
            .role("group")
            .label(self.title.clone())
            .w_full()
            .gap(s.sm)
            .child(head);
        if let Some(nav) = self.nav {
            shell = shell.child(sub_nav(t, &key, nav, (size, locale), layer));
        }
        shell
    }
}

fn sub_nav<S: 'static>(
    t: &Tokens,
    key: &str,
    nav: ShellNav<S>,
    (size, locale): (SizeClass, Locale),
    layer: &mut Vec<El>,
) -> El {
    let label = ShellWords::Sections.text(locale);
    let choose = nav.choose;
    match size.sub_nav() {
        SubNav::Segmented => SegmentedProps::new(format!("{key}{NAV}"), label, nav.options)
            .selected(Some(nav.current))
            .view(t, move |st: &mut S, i| choose(st, i)),
        SubNav::Select => {
            let current = nav.options.get(nav.current).cloned();
            let options = nav.options.clone();
            let toggle = nav.toggle;
            SelectProps::new(format!("{key}{NAV}"), label, nav.options)
                .current(current)
                .open(nav.open)
                .view(
                    t,
                    layer,
                    SelectEvents {
                        open: Box::new(move |st: &mut S, open| toggle(st, open)),
                        choose: Box::new(move |st: &mut S, picked: &str| {
                            if let Some(i) = options.iter().position(|o| o == picked) {
                                choose(st, i);
                            }
                        }),
                    },
                )
        },
    }
}
