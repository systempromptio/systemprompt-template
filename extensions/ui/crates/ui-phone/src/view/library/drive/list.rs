//! The Library's list: the scope header, search, upload and refresh, the
//! folder trail, and the folders and documents with their pictures.

use chrono::{DateTime, Datelike};
use systemprompt_models::documents::client::{DriveDocument, DriveFolder, ThumbnailKind};
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::{CHEVRON_LEFT, REFRESH};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Month, date};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, Icon, SurfaceFit, col, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit;
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::super::nav::glyph_box;
use super::super::super::states::{grouped_page, skeleton_row};
use super::super::super::{Ctx, control, touch};
use super::strings::LibraryWords as W;
use super::{say, word};
use crate::state::PhoneState;
use crate::state::library::{LibraryScope, Load, Thumb};

// Why: one muted line in a list's place (N4), said as a status.
pub(super) fn status(c: &Ctx<'_>, key: &str, words: String) -> El {
    role(c.t, c.size, TextRole::Body, words.clone())
        .key(key.to_owned())
        .role("status")
        .label(words)
        .color(c.t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(c.t.layout.space.md)
}

fn scopes(c: &Ctx<'_>, s: &PhoneState) -> El {
    let lib = &s.library;
    let mut options = vec![word(s, W::Recent).to_owned(), word(s, W::Mine).to_owned()];
    // Why: a scope the client cannot list is left out, never a dead choice.
    let offered = s.library_offers_all();
    if offered {
        options.push(word(s, W::Shared).to_owned());
    }
    if offered && lib.chat.is_some() {
        options.push(word(s, W::Chats).to_owned());
    }
    let selected = match lib.scope {
        LibraryScope::Recent => 0,
        LibraryScope::Mine => 1,
        LibraryScope::Shared => 2,
        LibraryScope::Chat(_) => 3,
    };
    SegmentedProps::new("library-scopes", word(s, W::ScopeLabel), options)
        .selected(Some(selected))
        .view(c.t, PhoneState::library_scope)
}

fn actions(c: &Ctx<'_>, s: &PhoneState) -> El {
    let upload = ButtonProps::new("library-upload", word(s, W::Upload))
        .size(control(c.size))
        .kind(ButtonKind::Secondary)
        .glyph(&kit::PLUS)
        .busy(s.library.uploading.is_some())
        .disabled(!s.library_offers_all())
        .view(c.t, PhoneState::library_upload_press);
    let refresh = ButtonProps::new("library-refresh", word(s, W::Refresh))
        .size(control(c.size))
        .kind(ButtonKind::Ghost)
        .glyph(&REFRESH)
        .busy(s.library.load == Load::Loading)
        .view(c.t, PhoneState::library_refresh);
    let buttons = row()
        .key("library-actions")
        .w_full()
        .gap(c.t.layout.space.sm)
        .child(touch(upload, c))
        .child(touch(refresh, c));
    if s.library_offers_all() {
        return buttons;
    }
    col()
        .key("library-actions-col")
        .w_full()
        .gap(c.t.layout.space.xs)
        .child(buttons)
        .child(status(
            c,
            "upload-not-offered",
            super::not_offered(s).to_owned(),
        ))
}

fn thumb(c: &Ctx<'_>, s: &PhoneState, document: &DriveDocument, shown: &Thumb) -> El {
    let side = Avatar::default_side(c.t);
    if let Some(pixels) = &shown.image {
        return el()
            .key("thumb")
            .size(side, side)
            .radius(c.t.layout.control_radius)
            .pixels_fit(pixels, SurfaceFit::Fill)
            .label(say(s, W::PictureOf, &[("name", &document.name)]));
    }
    let kind = shown
        .kind
        .unwrap_or_else(|| ThumbnailKind::from_mime(&document.mime_type));
    glyph_box(c, kind_glyph(kind))
}

const fn kind_glyph(kind: ThumbnailKind) -> &'static Icon {
    match kind {
        ThumbnailKind::Image => &kit::FILE_IMAGE,
        ThumbnailKind::Document | ThumbnailKind::Text | ThumbnailKind::Pdf => &kit::FILE_TEXT,
        _ => &kit::FILE,
    }
}

fn updated(s: &PhoneState, at: &str) -> Option<String> {
    let at = DateTime::parse_from_rfc3339(at).ok()?;
    let month = Month::from_number(u8::try_from(at.month()).ok()?)?;
    let day = u8::try_from(at.day()).ok()?;
    let when = date(s.locale, at.year(), month, day);
    Some(say(s, W::Updated, &[("date", &when)]))
}

fn folder_row(c: &Ctx<'_>, s: &PhoneState, folder: &DriveFolder) -> El {
    let kind = word(s, W::FolderKind);
    let picked = folder.clone();
    GroupedRow::new(
        format!("folder-{}", folder.id.as_str()),
        folder.name.clone(),
    )
    .subtitle(kind)
    .leading(glyph_box(c, &kit::FOLDER))
    .label(format!("{}, {kind}", folder.name))
    .chevron()
    .on_press(move |s: &mut PhoneState| s.library_folder(picked.clone()))
    .build(c.t)
}

fn document_row(c: &Ctx<'_>, s: &PhoneState, document: &DriveDocument, shown: &Thumb) -> El {
    let when = updated(s, &document.updated_at);
    let mut entry = GroupedRow::new(
        format!("library-doc-{}", document.id.as_str()),
        document.name.clone(),
    )
    .leading(thumb(c, s, document, shown))
    .label(when.as_ref().map_or_else(
        || document.name.clone(),
        |when| format!("{}, {when}", document.name),
    ))
    .chevron();
    if let Some(when) = when {
        entry = entry.subtitle(when);
    }
    let id = document.id.clone();
    let mime = document.mime_type.clone();
    entry
        .on_press(move |s: &mut PhoneState| s.library_open(id.clone(), &mime))
        .build(c.t)
}

fn listing(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let lib = &s.library;
    let leading = Some(Avatar::default_side(c.t));
    match &lib.load {
        Load::Loading => vec![
            col()
                .key("library-loading")
                .label(word(s, W::Loading))
                .busy(true)
                .w_full()
                .child(
                    GroupedCard::new("skeleton-card", grouped::inset(c.t, leading))
                        .rows((0..4).map(|i| skeleton_row(c, format!("row-{i}"), leading)))
                        .build(c.t),
                ),
        ],
        Load::Failed(why) => vec![
            InlineNotice::new(
                "library-failed",
                format!("{} {why}", word(s, W::ListFailed)),
            )
            .size_class(c.size)
            .action(word(s, W::Retry), PhoneState::library_refresh)
            .build(c.t),
        ],
        Load::Ready if lib.folders.is_empty() && lib.documents.is_empty() => {
            let query = lib.query.text.trim().to_owned();
            let words = if query.is_empty() {
                word(s, W::Empty).to_owned()
            } else {
                say(s, W::NoMatches, &[("query", &query)])
            };
            vec![status(c, "library-empty", words)]
        },
        Load::Ready => {
            let rows = lib
                .folders
                .iter()
                .map(|folder| folder_row(c, s, folder))
                .chain(
                    lib.documents
                        .iter()
                        .map(|(d, shown)| document_row(c, s, d, shown)),
                );
            vec![
                GroupedCard::new("library-rows", grouped::inset(c.t, leading))
                    .rows(rows)
                    .build(c.t),
            ]
        },
    }
}

pub(crate) fn library(c: &Ctx<'_>, s: &PhoneState) -> El {
    let lib = &s.library;
    let mut children = vec![
        scopes(c, s),
        TextFieldProps::new("library-search", word(s, W::Search))
            .placeholder(word(s, W::Search))
            .view_with(
                c.t,
                &lib.query,
                |s: &mut PhoneState| &mut s.library.query,
                |input| input.on_submit(|s: &mut PhoneState, _| s.library_refresh()),
            ),
        actions(c, s),
    ];
    if let Some(name) = &lib.uploading {
        children.push(
            InlineNotice::new("library-uploading", say(s, W::Uploading, &[("name", name)]))
                .size_class(c.size)
                .build(c.t),
        );
    }
    if let Some(folder) = lib.trail.last() {
        let above = lib
            .trail
            .iter()
            .rev()
            .nth(1)
            .map_or_else(|| word(s, W::Title).to_owned(), |f| f.name.clone());
        children.push(touch(
            ButtonProps::new("library-up", say(s, W::FolderUp, &[("folder", &above)]))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .glyph(&CHEVRON_LEFT)
                .view(c.t, PhoneState::library_folder_up),
            c,
        ));
        children.push(grouped::section_label(
            c.t,
            "library-folder",
            folder.name.clone(),
        ));
    }
    let threshold = c.size.hit_target(c.t);
    children.push(
        col()
            .key("library-list")
            .w_full()
            .gap(c.t.layout.space.md)
            .children(listing(c, s))
            .on_drag(move |s: &mut PhoneState, drag, _| s.library_pull(drag, threshold)),
    );
    if lib.cursor.is_some() && lib.load == Load::Ready {
        children.push(touch(
            ButtonProps::new("library-more", word(s, W::More))
                .size(control(c.size))
                .kind(ButtonKind::Secondary)
                .view(c.t, PhoneState::library_more),
            c,
        ));
    }
    grouped_page(c, s, "library", word(s, W::Title), children)
}
