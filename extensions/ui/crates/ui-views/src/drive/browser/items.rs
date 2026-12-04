//! One document as a grid card (its selection box and name, its menu, the
//! thumbnail slot and one quiet line of owner and time), and the words and
//! glyphs the table's cells share with it.

use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::caption;

use super::menus::row_menu;
use super::model::{Access, BrowserItem, BrowserPage, DocType, Owner, Thumb};
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};
use crate::drive::ago_words;

// Why: a Drive card's least width: a thumbnail a name of about twenty
// characters can sit under, so a Regular pane takes three columns.
const CARD_MIN: f32 = 176.0;

// Why: the thumbnail box's height, three quarters of the least card width,
// a page's landscape proportion.
const THUMB_HEIGHT: f32 = 132.0;

#[must_use]
pub fn item_key(id: &str) -> String {
    format!("browser-item-{id}")
}

// Why: an icon control or a box stands at least a touch target tall and
// wide at Compact, as the kit's buttons do through the shared helper.
pub(super) fn touch(t: &Tokens, control: El, size: SizeClass) -> El {
    let least = super::super::touch_target(t, size);
    control.min_h(least).min_w(least)
}

#[must_use]
pub const fn glyph(kind: DocType) -> &'static Icon {
    match kind {
        DocType::Folder => &glyphs::FOLDER,
        DocType::Document | DocType::Markdown => &glyphs::FILE_TEXT,
        DocType::Sheet => &sp_glyphs::SHEET,
        DocType::Slides => &sp_glyphs::DECK,
        DocType::Html => &glyphs::FILE_CODE,
        DocType::Pdf => &sp_glyphs::PDF,
        DocType::Image => &glyphs::FILE_IMAGE,
        DocType::Other => &glyphs::FILE,
    }
}

pub(super) const fn type_word(kind: DocType) -> W {
    match kind {
        DocType::Document => W::TypeDocument,
        DocType::Sheet => W::TypeSheet,
        DocType::Slides => W::TypeSlides,
        DocType::Pdf => W::TypePdf,
        DocType::Markdown => W::TypeMarkdown,
        DocType::Html => W::TypeHtml,
        DocType::Image => W::TypeImage,
        DocType::Folder => W::TypeFolder,
        DocType::Other => W::TypeOther,
    }
}

pub(super) fn owner_name(item: &BrowserItem, locale: Locale) -> Option<String> {
    match &item.owner {
        Owner::Me => Some(W::OwnerMe.text(locale).to_owned()),
        Owner::Person(name) => Some(name.clone()),
        Owner::Unknown => None,
    }
}

// Why: the card's one visible line: the owner and the time, or Trashed.
fn short(item: &BrowserItem, locale: Locale) -> String {
    if item.trashed {
        return W::Trashed.text(locale).to_owned();
    }
    let when = ago_words(locale, item.modified.ago_ms);
    match owner_name(item, locale) {
        Some(owner) => W::MetaLine.say(locale, &[("owner", &owner), ("when", &when)]),
        None => when,
    }
}

// Why: the owner is a person's name or You; a name not read yet is left
// out, never replaced by something that is not a name.
pub(super) fn meta(item: &BrowserItem, locale: Locale) -> String {
    if item.trashed {
        return W::Trashed.text(locale).to_owned();
    }
    let when = ago_words(locale, item.modified.ago_ms);
    let updated = W::Updated.say(locale, &[("when", &when)]);
    let Some(owner) = owner_name(item, locale) else {
        return updated;
    };
    format!("{}, {updated}", W::OwnedBy.say(locale, &[("name", &owner)]))
}

const fn access_word(access: Access) -> W {
    match access {
        Access::Share => W::AccessShare,
        Access::Edit => W::AccessEdit,
        Access::Comment => W::AccessComment,
        Access::View => W::AccessView,
    }
}

// Why: the access level is its own quiet label beside the row, not a part
// of the owner; the row's description carries it for a screen reader.
pub(super) fn access(
    t: &Tokens,
    item: &BrowserItem,
    size: SizeClass,
    locale: Locale,
) -> Option<El> {
    let word = access_word(item.access?).text(locale);
    Some(
        caption(t, size, word)
            .key(format!("{}-access", item_key(item.id.as_str())))
            .a11y_hidden(),
    )
}

pub(super) fn described(item: &BrowserItem, locale: Locale) -> String {
    let said = meta(item, locale);
    let Some(a) = item.access else {
        return said;
    };
    format!("{said}, {}", access_word(a).text(locale))
}

fn select<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    item: &BrowserItem,
    host: BrowserHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let id = item.id.clone();
    // Why: the box's visible label is the document's name, so the name and
    // its box are one control and the name is the box's accessible name; no
    // description is given, for the kit draws one as text.
    let boxed = CheckboxProps::new(
        format!("{}-select", item_key(id.as_str())),
        item.name.clone(),
        page.is_selected(&item.id),
    )
    .view(t, move |s: &mut S| {
        send(s, BrowserIntent::ToggleSelect(id.clone()));
    });
    touch(t, boxed, size)
}

fn thumb(t: &Tokens, item: &BrowserItem, input: &BrowserInput<'_>, locale: Locale) -> El {
    let key = format!("{}-thumb", item_key(item.id.as_str()));
    let slot = el()
        .key(key.clone())
        .w_full()
        .h(THUMB_HEIGHT)
        .radius(t.layout.control_radius)
        .items_center()
        .center_y();
    match item.thumb {
        Thumb::Ready => {
            let drawn = (input.thumb)(&item.id).unwrap_or_else(|| kind_mark(t, item.kind));
            slot.child(drawn)
        },
        Thumb::Loading => slot
            .child(Skeleton::new(format!("{key}-loading"), W::ThumbLoading.text(locale)).build(t)),
        Thumb::None => slot.child(kind_mark(t, item.kind)),
    }
}

fn kind_mark(t: &Tokens, kind: DocType) -> El {
    icon(glyph(kind), t.icons.lg)
        .color(t.kit.c.icon_muted)
        .a11y_hidden()
}

pub(super) fn grid<S: 'static>(
    t: &Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    // Why: the host gives the page's width; the grid gets it less the page's
    // gutters on both sides.
    let room = 2.0f32
        .mul_add(-super::page::gutter(t, page, size), page.width)
        .max(CARD_MIN);
    let mut grid = CardGrid::<S>::new("browser-grid", W::Items.text(locale), room, CARD_MIN)
        .locale(locale)
        .size_class(size);
    for item in &page.items {
        let send = host.send;
        let id = item.id.clone();
        // Why: the card's controls head it, so focus runs along a line of
        // cards in reading order before it drops to the next line.
        let top = row()
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .child(
                row()
                    .grow(1.0)
                    .shrink()
                    .min_w(t.layout.space.none)
                    .child(select(t, page, item, host, size)),
            )
            .child(row_menu(t, page, item, (size, send), layer));
        let foot = caption(t, size, short(item, locale))
            .truncate()
            .a11y_hidden();
        let foot = col()
            .gap(t.layout.space.xxs)
            .child(foot)
            .children(access(t, item, size, locale));
        let body = col()
            .key(item_key(item.id.as_str()))
            .role("listitem")
            .label(item.name.clone())
            .description(described(item, locale))
            .w_full()
            .gap(t.layout.space.xs)
            .child(top)
            .child(thumb(t, item, input, locale))
            .child(foot)
            .focusable(true)
            .on_press(move |s: &mut S| send(s, BrowserIntent::Open(id.clone())));
        grid = grid.card(GridCard {
            id: item.id.as_str().to_owned(),
            label: item.name.clone(),
            body,
        });
    }
    grid.build(t, &DragState::default())
}
