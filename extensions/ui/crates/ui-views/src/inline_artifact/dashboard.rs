//! A dashboard body: its blocks in the kit's grid, each drawn read-only by
//! the same body function as a whole artifact. A dashboard inside a block is
//! never drawn; that block says so instead.

use systemprompt_ui_components::dashboard_grid::{DashboardGrid, GridCell, Span};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::artifact::{ArtifactSay, Block, BlockSpan};

use super::body::read_only;
use super::keys::{block_cell_key, part_key};

pub(super) fn dashboard<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    stem: &str,
    blocks: &[Block],
) -> El {
    let mut grid = DashboardGrid::new(part_key(stem, "dashboard"));
    for (i, block) in blocks.iter().enumerate() {
        let key = block_cell_key(stem, i);
        let title = block.title.clone().unwrap_or_default();
        let body = if block.nested() {
            InlineNotice::new(
                part_key(&format!("{stem}-block-{i}"), "nested"),
                ArtifactSay::NestedBlock.text(locale),
            )
            .size_class(size)
            .build(t)
        } else {
            read_only::<S>(
                t,
                (locale, size),
                (&format!("{stem}-block-{i}"), &title),
                &block.body,
            )
        };
        grid = grid.cell(GridCell {
            key,
            title: block.title.clone(),
            span: span(block.span),
            body,
        });
    }
    grid.build(t, size, locale)
}

#[must_use]
pub(super) const fn span(span: BlockSpan) -> Span {
    match span {
        BlockSpan::One => Span::One,
        BlockSpan::Two => Span::Two,
        BlockSpan::Full => Span::Full,
    }
}
