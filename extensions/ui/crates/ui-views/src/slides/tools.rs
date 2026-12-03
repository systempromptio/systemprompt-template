//! The deck's tool row: icon groups on the kit toolbar, the slide commands,
//! then the shapes a slide takes, with Present at the trailing end.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::toolbar::{Tool, ToolGroup, ToolbarProps};
use systemprompt_ui_components::{glyphs, typography};

use super::model::SlideDeck;
use super::words::SlidesWords as W;
use super::{SlidesHost, SlidesIntent, dispatch};

fn trailing<S: SlidesHost>(t: &Tokens, deck: &SlideDeck, size: SizeClass) -> El {
    let locale = deck.locale;
    let present = IconButtonProps::new("slides-present", &glyphs::PRESENT, W::Present.text(locale))
        .kind(IconButtonKind::Primary)
        .disabled(deck.slides.is_empty())
        .view(t, |s: &mut S| dispatch(s, &SlidesIntent::Present))
        .min_h(size.hit_target(t))
        .min_w(size.hit_target(t));
    let mut end = row()
        .key("slides-trailing")
        .gap(t.layout.space.sm)
        .center_y();
    if !deck.editable {
        end = end.child(
            typography::caption(t, size, W::ReadOnly.text(locale))
                .wrap()
                .min_w(t.layout.space.none)
                .shrink(),
        );
    }
    end.child(present)
}

pub(super) fn bar<S: SlidesHost>(
    t: &Tokens,
    deck: &SlideDeck,
    more_open: bool,
    (width, size): (f32, SizeClass),
    layer: &mut Vec<El>,
) -> El {
    let locale = deck.locale;
    let none = deck.slides.is_empty();
    let single = deck.slides.len() <= 1;
    let mut props = ToolbarProps::<SlidesIntent>::new("slides-bar", W::Bar.text(locale))
        .locale(locale)
        .fit(width - size.hit_target(t) - t.layout.space.sm, size)
        .more_open(more_open)
        .trailing(trailing::<S>(t, deck, size));
    if deck.editable {
        let slide = ToolGroup::new()
            .tool(Tool::icon(
                "slides-add",
                &kit_glyphs::PLUS,
                W::AddSlide.text(locale),
                SlidesIntent::AddSlide,
            ))
            .tool(
                Tool::icon(
                    "slides-duplicate",
                    &kit_glyphs::COPY,
                    W::Duplicate.text(locale),
                    SlidesIntent::DuplicateSlide,
                )
                .low()
                .disabled(none),
            )
            .tool(
                Tool::icon(
                    "slides-delete",
                    &kit_glyphs::CLOSE,
                    W::Delete.text(locale),
                    SlidesIntent::DeleteSlide,
                )
                .disabled(single),
            );
        let shapes = ToolGroup::new()
            .tool(
                Tool::icon(
                    "slides-text",
                    &glyphs::TEXT_STYLE,
                    W::AddText.text(locale),
                    SlidesIntent::AddTextBox,
                )
                .low()
                .disabled(none),
            )
            .tool(
                Tool::icon(
                    "slides-image",
                    &kit_glyphs::FILE_IMAGE,
                    W::AddImage.text(locale),
                    SlidesIntent::AddImage,
                )
                .low()
                .disabled(none),
            );
        props = props.group(slide).group(shapes);
    }
    props.build(
        t,
        layer,
        |s: &mut S, intent: SlidesIntent| {
            s.slides().state.more_open = false;
            dispatch(s, &intent);
        },
        |s: &mut S, open: bool| s.slides().state.more_open = open,
    )
}
