//! A comment's body drawn from its blocks: each paragraph and list item one
//! wrapping text whose bold, italic, code, link and mention runs are styled
//! ranges, so nothing in the body is ever read as markup. A mention is a
//! chip in the accent tint naming the person as the host knows them now,
//! the token's own label when the host does not know the id. A link is a
//! Tab stop that opens in the system browser.

use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::Person;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::text::Span;
use systemprompt_ui_components::theme::rune::{Color, El, Link, Tx, col, row};
use systemprompt_ui_components::typography;

use super::inline::Inline;
use super::parse::{Block, parse_body};
use super::words::BodyWords;

pub const MAX_LABEL: usize = 120;

type Cx = (SizeClass, Locale);

struct Ink {
    chip_bg: Color,
    chip_fg: Color,
    code_bg: Color,
    link: Color,
    pad: f32,
}

#[derive(Default)]
struct Flat {
    text: String,
    spans: Vec<Span>,
    links: Vec<(usize, usize, String)>,
}

impl Flat {
    fn mark(&mut self, from: usize, span: impl FnOnce(Span) -> Span) {
        let end = self.text.len();
        if end > from {
            self.spans.push(span(Span::new(from, end)));
        }
    }
}

// Why: the name the host knows the person by now wins over the label the
// token was written with; the chip's words stop at core's label cap.
#[must_use]
pub fn mention_name(label: &str, id: Option<&str>, people: &[Person]) -> String {
    let known = id
        .and_then(|id| people.iter().find(|p| p.id == id))
        .map(|p| p.name.trim())
        .filter(|name| !name.is_empty());
    let name: String = known.unwrap_or(label).chars().take(MAX_LABEL).collect();
    format!("@{name}")
}

fn flatten(nodes: &[Inline], people: &[Person], ink: Option<&Ink>, out: &mut Flat) {
    for node in nodes {
        let from = out.text.len();
        match node {
            Inline::Text(words) => out.text.push_str(words),
            Inline::Code(code) => {
                out.text.push_str(code);
                if let Some(ink) = ink {
                    out.mark(from, |s| s.mono().bg(ink.code_bg, ink.pad));
                }
            },
            Inline::Strong(kids) => {
                flatten(kids, people, ink, out);
                out.mark(from, Span::bold);
            },
            Inline::Em(kids) => {
                flatten(kids, people, ink, out);
                out.mark(from, Span::italic);
            },
            Inline::Link { href, label } => {
                flatten(label, people, ink, out);
                if let Some(ink) = ink {
                    out.mark(from, |s| s.color(ink.link).underline(ink.link));
                }
                if out.text.len() > from {
                    out.links.push((from, out.text.len(), href.clone()));
                }
            },
            Inline::Mention { label, id } => {
                out.text
                    .push_str(&mention_name(label, id.as_deref(), people));
                if let Some(ink) = ink {
                    out.mark(from, |s| s.color(ink.chip_fg).bg(ink.chip_bg, ink.pad));
                }
            },
        }
    }
}

// Why: the words a screen reader hears for the whole body, with each
// mention named as it is drawn.
#[must_use]
pub fn plain_text(body: &str, people: &[Person]) -> String {
    let words = |nodes: &[Inline]| {
        let mut flat = Flat::default();
        flatten(nodes, people, None, &mut flat);
        flat.text
    };
    parse_body(body)
        .iter()
        .map(|block| match block {
            Block::Paragraph(nodes) => words(nodes),
            Block::List { items, .. } => items
                .iter()
                .map(|n| words(n))
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Code(code) => code.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn line<S: 'static>(
    t: &Tokens,
    key: String,
    nodes: &[Inline],
    people: &[Person],
    size: SizeClass,
) -> (El, bool) {
    let accent = Tone::Accent.colors(t);
    let ink = Ink {
        chip_bg: accent.bg,
        chip_fg: accent.fg,
        code_bg: Tone::Neutral.colors(t).bg,
        link: accent.fg,
        pad: t.layout.space.xxs,
    };
    let mut flat = Flat::default();
    flatten(nodes, people, Some(&ink), &mut flat);
    let linked = !flat.links.is_empty();
    let mut el = typography::body(t, size, flat.text)
        .key(key)
        .spans(flat.spans)
        .wrap();
    for (from, end, href) in flat.links {
        el = el.link(Link::new(from..end, href.clone()).href(href));
    }
    if linked {
        el = el.on_link(|_: &mut S, url: &str, tx: &mut Tx| {
            // Why: discard-ok: a link the system cannot open stays drawn as
            // its address, which the reader can select and copy.
            drop(tx.open_url(url));
        });
    }
    (el, linked)
}

fn list<S: 'static>(
    t: &Tokens,
    key: &str,
    (ordered, items): (bool, &[Vec<Inline>]),
    people: &[Person],
    (size, locale): Cx,
) -> (El, bool) {
    let s = &t.layout.space;
    let mut linked = false;
    let rows: Vec<El> = items
        .iter()
        .enumerate()
        .map(|(n, nodes)| {
            let marker = if ordered {
                format!("{}.", n + 1)
            } else {
                BodyWords::Bullet.text(locale).to_owned()
            };
            let (words, has) = line::<S>(t, format!("{key}-{n}"), nodes, people, size);
            linked |= has;
            row()
                .role("listitem")
                .w_full()
                .gap(s.xs)
                .child(typography::body(t, size, marker).a11y_hidden())
                .child(col().grow(1.0).shrink().min_w(s.none).child(words))
        })
        .collect();
    (
        col()
            .key(key.to_owned())
            .role("list")
            .w_full()
            .gap(s.xxs)
            .children(rows),
        linked,
    )
}

// Why: with no link or code in it the body is read once, through the label
// its row carries; a link or a code block's Copy keeps the body in the tree
// so each is a Tab stop.
pub fn comment_body<S: 'static>(
    t: &Tokens,
    key: &str,
    body: &str,
    people: &[Person],
    cx: Cx,
) -> El {
    let (size, locale) = cx;
    let mut linked = false;
    let parts: Vec<El> = parse_body(body)
        .iter()
        .enumerate()
        .map(|(b, block)| {
            let (el, has) = match block {
                Block::Paragraph(nodes) => line::<S>(t, format!("{key}-p{b}"), nodes, people, size),
                Block::List { ordered, items } => {
                    list::<S>(t, &format!("{key}-list{b}"), (*ordered, items), people, cx)
                },
                Block::Code(code) => (
                    CodeBlock::new(format!("{key}-code{b}"), code.clone())
                        .locale(locale)
                        .size_class(size)
                        .view(t, |_: &mut S| {}),
                    true,
                ),
            };
            linked |= has;
            el
        })
        .collect();
    let group = col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .children(parts);
    if linked { group } else { group.a11y_hidden() }
}
