//! The knowledge console a manager of the knowledge base sees: the index's
//! figures, every space, and a new space made by name.
//!
//! The view is pure: the host maps core's console figures and tree onto
//! [`KnowledgeConsolePage`] and every press comes back as a
//! [`KnowledgeConsoleIntent`].

mod words;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use crate::governance::touch_height;
use crate::transcript::{Binding, IntoMake, Make, RowRef, palette};
use words::ConsoleWords as W;

pub const KNOWLEDGE_CONSOLE_KEY: &str = "knowledge-console";
pub const KNOWLEDGE_CONSOLE_NAME_KEY: &str = "knowledge-console-name";
pub const KNOWLEDGE_CONSOLE_CREATE_KEY: &str = "knowledge-console-create";
pub const KNOWLEDGE_CONSOLE_SPACES_KEY: &str = "knowledge-console-spaces";

/// The index's counts as the console shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConsoleFigures {
    pub spaces: i64,
    pub documents: i64,
    pub variants: i64,
    pub chunks: i64,
    pub assets: i64,
    pub pending: i64,
    pub failed: i64,
}

/// One space as the console lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleSpace {
    pub id: RowRef,
    pub name: String,
    pub slug: String,
    pub documents: usize,
}

/// The console's state: its figures once read, its spaces and what failed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeConsolePage {
    pub locale: Locale,
    pub figures: Option<ConsoleFigures>,
    pub spaces: Vec<ConsoleSpace>,
    pub problem: Option<String>,
    pub creating: bool,
}

/// What a press or a key on the console asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeConsoleIntent {
    Close,
    Create,
    Refresh,
}

impl IntoMake<Self> for KnowledgeConsoleIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

/// How the console hands its intents and its name field to the host.
#[derive(Debug)]
pub struct KnowledgeConsoleHost<S> {
    pub send: fn(&mut S, KnowledgeConsoleIntent),
    pub name: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for KnowledgeConsoleHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for KnowledgeConsoleHost<S> {}

#[must_use]
pub fn knowledge_console_bindings(locale: Locale) -> Vec<Binding<KnowledgeConsoleIntent>> {
    vec![
        palette(KnowledgeConsoleIntent::Close, W::CmdClose.text(locale)),
        palette(KnowledgeConsoleIntent::Create, W::CmdCreate.text(locale)),
        palette(KnowledgeConsoleIntent::Refresh, W::CmdRefresh.text(locale)),
    ]
}

fn press<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    size: SizeClass,
    (send, intent): (fn(&mut S, KnowledgeConsoleIntent), KnowledgeConsoleIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent))
        .min_h(touch_height(t, size))
}

fn figures(t: &Tokens, page: &KnowledgeConsolePage, size: SizeClass) -> El {
    let l = page.locale;
    let mut out = col()
        .key("knowledge-console-figures")
        .role("list")
        .label(W::Figures.text(l))
        .gap(t.layout.space.xxs);
    let Some(f) = page.figures else {
        return out.child(typography::caption(t, size, W::Loading.text(l)));
    };
    let lines = [
        (W::Spaces, f.spaces),
        (W::Documents, f.documents),
        (W::Variants, f.variants),
        (W::Chunks, f.chunks),
        (W::Files, f.assets),
        (W::Pending, f.pending),
        (W::Failed, f.failed),
    ];
    for (word, value) in lines {
        let said = W::Figure.say(l, &[("label", word.text(l)), ("value", &value.to_string())]);
        out = out.child(
            typography::caption(t, size, said.clone())
                .role("listitem")
                .label(said),
        );
    }
    out
}

fn spaces(t: &Tokens, page: &KnowledgeConsolePage, size: SizeClass) -> El {
    let l = page.locale;
    let mut out = col()
        .key(KNOWLEDGE_CONSOLE_SPACES_KEY)
        .role("list")
        .label(W::Spaces.text(l))
        .gap(t.layout.space.xxs);
    if page.spaces.is_empty() {
        return out.child(typography::caption(t, size, W::NoSpaces.text(l)));
    }
    for space in &page.spaces {
        let said = W::SpaceLine.say(
            l,
            &[
                ("name", space.name.as_str()),
                ("slug", space.slug.as_str()),
                ("count", &space.documents.to_string()),
            ],
        );
        out = out.child(
            typography::body(t, size, said.clone())
                .key(format!("knowledge-console-space-{}", space.id.0))
                .role("listitem")
                .label(said),
        );
    }
    out
}

fn create<S: 'static>(
    t: &Tokens,
    page: &KnowledgeConsolePage,
    edit: &TextEdit,
    host: KnowledgeConsoleHost<S>,
    size: SizeClass,
) -> El {
    let l = page.locale;
    let send = host.send;
    let field = TextFieldProps::new(KNOWLEDGE_CONSOLE_NAME_KEY, W::NewSpace.text(l))
        .placeholder(W::NewSpaceHint.text(l))
        .view_with(t, edit, host.name, |input| {
            input.on_submit(move |s: &mut S, _| send(s, KnowledgeConsoleIntent::Create))
        })
        .grow(1.0)
        .min_h(touch_height(t, size));
    let label = if page.creating {
        W::Creating
    } else {
        W::Create
    };
    row()
        .key("knowledge-console-new")
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .child(field)
        .child(press(
            t,
            (
                KNOWLEDGE_CONSOLE_CREATE_KEY,
                label.text(l),
                ButtonKind::Primary,
            ),
            size,
            (send, KnowledgeConsoleIntent::Create),
        ))
}

pub fn knowledge_console<S: 'static>(
    t: &Tokens,
    (page, edit): (&KnowledgeConsolePage, &TextEdit),
    host: KnowledgeConsoleHost<S>,
    size: SizeClass,
) -> El {
    let l = page.locale;
    let head = row()
        .key("knowledge-console-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(typography::section_title(t, size, W::Title.text(l)).grow(1.0))
        .child(press(
            t,
            (
                "knowledge-console-refresh",
                W::Refresh.text(l),
                ButtonKind::Ghost,
            ),
            size,
            (host.send, KnowledgeConsoleIntent::Refresh),
        ))
        .child(press(
            t,
            (
                "knowledge-console-close",
                W::Close.text(l),
                ButtonKind::Secondary,
            ),
            size,
            (host.send, KnowledgeConsoleIntent::Close),
        ));
    col()
        .key(KNOWLEDGE_CONSOLE_KEY)
        .role("region")
        .label(W::Title.text(l))
        .w_full()
        .gap(t.layout.space.md)
        .child(head)
        .children(page.problem.as_ref().map(|p| {
            typography::meta(t, size, p.clone())
                .key("knowledge-console-problem")
                .role("alert")
                .label(p.clone())
                .wrap()
        }))
        .child(figures(t, page, size))
        .child(typography::item_title(t, size, W::Spaces.text(l)))
        .child(spaces(t, page, size))
        .child(create(t, page, edit, host, size))
}
