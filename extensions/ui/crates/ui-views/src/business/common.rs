//! What the business pages share: the page's frame (its gutter, heading and
//! scroll), the read's state drawn in place of the content, a small action
//! button, a pressable row and a section.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::strings::{BizWords as W, say, word};
use crate::frame::work::Place;
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, skeleton_rows_in, touch_height, two_line_height,
};
use crate::look::control_height;

const PAGE_MAX_WIDTH: f32 = 1360.0;
const SKELETON_ROWS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flow {
    Scroll,
    Fill,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PageFrame<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub place: Place,
    pub size: SizeClass,
    pub flow: Flow,
}

pub(super) const fn gutter(t: &Tokens, place: Place, size: SizeClass) -> f32 {
    match place {
        Place::Centre if !size.is_compact() => t.layout.space.lg,
        Place::Centre | Place::Pane => t.layout.space.sm,
    }
}

// Why: the shared page header: the heading with the page's own steps
// trailing it, then the body, in the gutter the place gives.
pub(super) fn page(t: &Tokens, frame: &PageFrame<'_>, trailing: Vec<El>, body: Vec<El>) -> El {
    let s = &t.layout.space;
    let size = frame.size;
    let heading = typography::section_title(t, size, frame.title)
        .key(format!("{}-title", frame.key))
        .role("heading")
        .label(frame.title)
        .level(1)
        .truncate()
        .shrink()
        .min_w(s.none);
    let header = row()
        .key(format!("{}-header", frame.key))
        .w_full()
        .min_h(control_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(heading)
        .child(row().grow(1.0))
        .children(trailing);
    let mut column = col()
        .key(format!("{}-column", frame.key))
        .w_full()
        .max_w(PAGE_MAX_WIDTH)
        .px(gutter(t, frame.place, size))
        .pt(s.md)
        .pb(s.lg)
        .gap(s.md)
        .child(header)
        .children(body);
    let mut region = col()
        .key(frame.key.to_owned())
        .role("region")
        .label(frame.title)
        .w_full()
        .min_w(s.none)
        .h_full()
        .min_h(s.none)
        .items_center();
    match frame.flow {
        Flow::Scroll => {
            region = region
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(s.lg);
        },
        Flow::Fill => {
            column = column.h_full().min_h(s.none);
        },
    }
    region.child(column)
}

// Why: loading, a failed read and an empty page stand where the content
// would; a ready or stale page draws its content, so this is `None`.
pub(super) fn load_state<S: 'static>(
    t: &Tokens,
    (key, what): (&str, &str),
    load: &PageLoad,
    (size, locale): (SizeClass, Locale),
    retry: impl Fn(&mut S) + 'static,
) -> Option<El> {
    match load {
        PageLoad::Loading => Some(skeleton_rows_in(
            t,
            &format!("{key}-loading"),
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            locale,
        )),
        PageLoad::Failed { cause } => {
            let title = say(locale, W::ReadFailed, &[("what", what)]);
            let again = ButtonProps::new(format!("{key}-retry"), word(locale, W::Retry))
                .kind(ButtonKind::Secondary)
                .view(t, retry);
            let failed_key = format!("{key}-failed");
            let failure = Failure {
                key: &failed_key,
                title: &title,
                cause,
            };
            Some(failed_in(t, &failure, size, again, locale))
        },
        PageLoad::Ready
        | PageLoad::Empty
        | PageLoad::Offline
        | PageLoad::Refused(_)
        | PageLoad::Stale { .. } => None,
    }
}

// Why: a small button on a pointer, a touch target at Compact.
pub(super) fn action<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    (kind, busy): (ButtonKind, bool),
    send: fn(&mut S, I),
    intent: I,
    size: SizeClass,
) -> El {
    ButtonProps::new(key.to_owned(), label)
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

pub(super) fn pressable<S: 'static, I: Clone + 'static>(
    row: ListRow,
    size: SizeClass,
    send: fn(&mut S, I),
    intent: I,
) -> ListRow {
    row.size_class(size)
        .on_press(move |s: &mut S| send(s, intent.clone()))
}

// Why: a titled block of rows, or its one muted line when it has none.
pub(super) fn section(
    t: &Tokens,
    (key, title): (&str, &str),
    rows: Vec<El>,
    (size, empty): (SizeClass, &str),
) -> El {
    let body = if rows.is_empty() {
        vec![muted_line(t, &format!("{key}-empty"), empty, size)]
    } else {
        rows
    };
    col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(SectionHeader::new(format!("{key}-title"), title).build(t))
        .children(body)
}
