//! The Markdown source view: the live document written out as Markdown in
//! core's dialect, read only. Edits happen in the rich view, so both always
//! show the same session state.

use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::EditorChrome;
use super::words::ChromeWords as W;

pub(super) const SOURCE_KEY: &str = "editor-source-view";

impl EditorChrome {
    // Why: ToggleSource's answer: the host hands the document written as
    // Markdown to show the source, or none to go back to the rich view.
    pub fn show_source(&mut self, markdown: Option<String>) {
        self.source = markdown;
    }
}

pub(super) fn view<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass, markdown: &str) -> El {
    let code = CodeBlock::new("editor-markdown", markdown)
        .locale(locale)
        .language("markdown")
        .wrap(true)
        .size_class(size)
        .view(t, |_: &mut S| {});
    col()
        .key(SOURCE_KEY)
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.xs)
        .px(t.layout.space.md)
        .child(typography::meta(t, size, W::SourceNote.text(locale)).wrap())
        .child(
            ScrollArea::new("editor-source-scroll")
                .child(code)
                .build(t)
                .grow(1.0),
        )
}
