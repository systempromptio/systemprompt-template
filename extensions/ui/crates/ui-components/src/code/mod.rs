//! A block of code: a language label, a copy button, and the code in syntax
//! colours, wrapped to the block or, unwrapped, scrolling sideways under an
//! overlay scroll bar with its edges fading.
//!
//! Composed from Rune primitives (rune-kit has a code frame only inside its
//! markdown); the colours are ui-theme's syntax colours through rune-kit's
//! syntax theme.

mod strings;

pub use strings::CodeWords;

use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, rich, row, text};
use crate::theme::rune_kit::syntax::{self, Syntax, SyntaxTheme};
use crate::theme::rune_kit::{IconButton, ScrollBar, ScrollBarStyle};

// Why: rune-kit has fewer kinds than ui-theme has roles. Constants share
// the number colour and markup tags the keyword colour, as rune-kit's kinds
// do; parameters take the variable colour, regular expressions the string's.
pub fn syntax_theme(t: &Tokens) -> SyntaxTheme {
    let s = &t.syntax;
    SyntaxTheme::from_kit(&t.kit)
        .with(Syntax::Keyword, s.keyword)
        .with(Syntax::String, s.string)
        .with(Syntax::Regex, s.string)
        .with(Syntax::Comment, s.comment)
        .with(Syntax::Function, s.function)
        .with(Syntax::Type, s.type_name)
        .with(Syntax::Number, s.number)
        .with(Syntax::Operator, s.operator)
        .with(Syntax::Punctuation, s.punctuation)
        .with(Syntax::Variable, s.variable)
        .with(Syntax::Parameter, s.variable)
        .with(Syntax::Property, s.property)
        .with(Syntax::Attribute, s.attribute)
        .with(Syntax::Inserted, t.diff.added_fg)
        .with(Syntax::Deleted, t.diff.removed_fg)
}

/// What a code block shows. The caller owns whether the copy has happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBlock {
    key: String,
    source: String,
    language: Option<String>,
    copied: bool,
    copy_disabled: bool,
    wrap: bool,
    class: SizeClass,
    locale: Locale,
}

impl CodeBlock {
    pub fn new(key: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            source: source.into(),
            language: None,
            copied: false,
            copy_disabled: false,
            wrap: false,
            class: SizeClass::Regular,
            locale: Locale::default(),
        }
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    // Why: the caller owns the copied flag, so the button shows it until cleared.
    #[must_use]
    pub const fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    #[must_use]
    pub const fn copy_disabled(mut self, disabled: bool) -> Self {
        self.copy_disabled = disabled;
        self
    }

    // Why: wrapping is the caller's toggle; switching it reflows the block
    // on the disclosure token rather than jumping to the new height.
    #[must_use]
    pub const fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    // Why: on a touch size class the copy button is the touch target (N9).
    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    pub fn label(&self) -> String {
        self.language.as_ref().map_or_else(
            || CodeWords::Code.text(self.locale).to_owned(),
            |lang| CodeWords::CodeIn.say(self.locale, &[("lang", lang)]),
        )
    }

    // Why: the copy button puts the source on the clipboard,
    // then calls `on_copy` so the caller can mark it copied.
    pub fn view<S: 'static>(&self, t: &Tokens, on_copy: impl Fn(&mut S) + 'static) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let found = syntax::highlight(self.language.as_deref(), &self.source);
        let spans = syntax_theme(t).spans(&found, 0);
        let (glyph, copy_label) = if self.copied {
            (k.glyph.check, CodeWords::Copied.text(self.locale))
        } else {
            (k.glyph.copy, CodeWords::Copy.text(self.locale))
        };
        let source = self.source.clone();
        let copy = IconButton::new(glyph)
            .label(copy_label)
            .disabled(self.copy_disabled)
            .on_press_tx(move |state: &mut S, tx| {
                tx.copy(source.clone());
                on_copy(state);
            })
            .build(k)
            .key(format!("{}-copy", self.key))
            .checked(self.copied);
        let copy = if self.class.is_compact() {
            let hit = self.class.hit_target(t);
            copy.size(hit, hit)
        } else {
            copy
        };
        let header = row()
            .key(format!("{}-header", self.key))
            .w_full()
            .center_y()
            .gap(s.sm)
            .px(s.md)
            .py(s.xxs)
            .child(
                text(self.language.clone().unwrap_or_default())
                    .key(format!("{}-language", self.key))
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .grow(1.0)
                    .a11y_hidden(),
            )
            .child(copy);
        let source = rich(self.source.clone(), spans)
            .key(format!("{}-source", self.key))
            .font(k.ty.mono)
            .color(k.c.text_base);
        let body = row()
            .key(format!("{}-scroll", self.key))
            .w_full()
            .px(s.md)
            .pb(s.sm);
        let bar = ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover)
            .horizontal();
        // Why: the lines take their new wrap at once; travelling the text's
        // width across hundreds of points would read as a lurch, while the
        // block's height still springs to fit them.
        let body = if self.wrap {
            body.child(source.wrap().w_full().instant_changes())
        } else {
            body.scroll_x()
                .scroll_edge_fade(s.lg)
                .child(source.instant_changes())
                .scroll_bar_styled(bar)
        };
        let block = col()
            .key(self.key.clone())
            .role("group")
            .label(self.label())
            .w_full()
            .fill(k.c.layer_01)
            .radius(k.radius.md)
            .child(header)
            .child(body);
        crate::motion::disclosure(t, block)
    }
}
