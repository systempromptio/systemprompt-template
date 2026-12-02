//! The pushed reader: the panes header, and the document itself as text
//! paragraphs, a picture, or a PDF one page at a time.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::rune::{El, Pixels, col, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs::ARROW_RIGHT;
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::super::states::grouped_page;
use super::super::super::{Ctx, control, touch};
use super::list::status;
use super::strings::LibraryWords as W;
use super::{comments, say, share, word};
use crate::state::PhoneState;
use crate::state::library::{ReaderBody, ReaderPane};

fn panes(c: &Ctx<'_>, s: &PhoneState) -> El {
    let options = vec![
        word(s, W::PaneRead).to_owned(),
        word(s, W::PaneComments).to_owned(),
        word(s, W::PaneShare).to_owned(),
    ];
    let selected = match s.library.reader.pane {
        ReaderPane::Read => 0,
        ReaderPane::Comments => 1,
        ReaderPane::Share => 2,
    };
    SegmentedProps::new("reader-panes", word(s, W::PaneLabel), options)
        .selected(Some(selected))
        .view(c.t, PhoneState::library_pane)
}

// Why: a picture with only its width set takes its own ratio.
fn picture(c: &Ctx<'_>, key: &str, label: String, pixels: &Pixels) -> El {
    el().key(key.to_owned())
        .w_full()
        .radius(c.t.layout.control_radius)
        .pixels(pixels)
        .role("img")
        .label(label)
}

fn pdf(c: &Ctx<'_>, s: &PhoneState, pages: usize, page: usize, shown: Option<&Pixels>) -> Vec<El> {
    let number = (page + 1).to_string();
    let count = pages.to_string();
    let at = say(s, W::PageOf, &[("page", &number), ("count", &count)]);
    let sheet = shown.map_or_else(
        || {
            status(
                c,
                "pdf-loading",
                say(s, W::PageLoading, &[("page", &number)]),
            )
        },
        |pixels| picture(c, "pdf-page", at.clone(), pixels),
    );
    let turn = row()
        .key("pdf-turn")
        .w_full()
        .gap(c.t.layout.space.sm)
        .center_y()
        .child(touch(
            ButtonProps::new("pdf-previous", word(s, W::Previous))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .glyph(&CHEVRON_LEFT)
                .disabled(page == 0)
                .view(c.t, |s: &mut PhoneState| s.library_turn(false)),
            c,
        ))
        .child(
            role(c.t, c.size, TextRole::Body, at)
                .key("pdf-at")
                .color(c.t.phone.text_secondary)
                .grow(1.0),
        )
        .child(touch(
            ButtonProps::new("pdf-next", word(s, W::Next))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .glyph(&ARROW_RIGHT)
                .disabled(page + 1 >= pages)
                .view(c.t, |s: &mut PhoneState| s.library_turn(true)),
            c,
        ));
    vec![sheet, turn]
}

fn body(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let reader = &s.library.reader;
    let name = reader
        .detail
        .as_ref()
        .map_or_else(String::new, |detail| detail.document.name.clone());
    match &reader.body {
        ReaderBody::Loading => vec![status(c, "reader-loading", word(s, W::Opening).to_owned())],
        ReaderBody::Unreadable => vec![status(
            c,
            "reader-unreadable",
            word(s, W::Unreadable).to_owned(),
        )],
        ReaderBody::Failed(why) => vec![
            InlineNotice::new("reader-failed", format!("{} {why}", word(s, W::BodyFailed)))
                .size_class(c.size)
                .build(c.t),
        ],
        ReaderBody::Image(pixels) => vec![picture(
            c,
            "reader-image",
            say(s, W::PictureOf, &[("name", &name)]),
            pixels,
        )],
        ReaderBody::Pdf { pages, page, shown } => pdf(c, s, *pages, *page, shown.as_ref()),
        ReaderBody::Text(paragraphs) => vec![
            col()
                .key("reader-text")
                .role("group")
                .label(name)
                .w_full()
                .px(c.t.layout.space.md)
                .gap(c.t.layout.space.sm)
                .children(paragraphs.iter().enumerate().map(|(index, paragraph)| {
                    role(c.t, c.size, TextRole::Body, paragraph.clone())
                        .key(format!("para-{index}"))
                        .color(c.t.phone.text)
                        .wrap()
                })),
        ],
    }
}

pub(crate) fn reader(c: &Ctx<'_>, s: &PhoneState) -> El {
    let reader = &s.library.reader;
    let mut children = vec![panes(c, s)];
    if let Some(path) = reader.detail.as_ref().and_then(|d| d.folder_path.clone()) {
        children.push(
            role(c.t, c.size, TextRole::Caption, path)
                .key("reader-path")
                .color(c.t.phone.text_tertiary)
                .px(c.t.layout.space.md),
        );
    }
    children.extend(match reader.pane {
        ReaderPane::Read => body(c, s),
        ReaderPane::Comments => comments::pane(c, s),
        ReaderPane::Share => share::pane(c, s),
    });
    grouped_page(c, s, "reader", &super::reader_title(s), children)
}
