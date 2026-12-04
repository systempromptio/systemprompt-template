// The deck view's test host: a deck of three slides, the view's state, the
// edits and requests it sent, and a fake replica that applies each edit to
// the deck the way core's slide writes do, minting ids in order.

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::slides::{
    DeckFrame, DeckLayout, DeckParagraph, DeckPeer, DeckShape, DeckShapeKind, DeckSlide,
    SLIDE_HEIGHT, SLIDE_WIDTH, SlideDeck, SlideOp, SlidesAccess, SlidesHost, SlidesRequest,
    SlidesRoom, SlidesState, slides_present, slides_view,
};

use crate::views_support::tokens;

pub(crate) struct SlidesApp {
    pub brand: Embedded,
    pub dark: bool,
    pub room: SlidesRoom,
    pub deck: SlideDeck,
    pub state: SlidesState,
    pub ops: Vec<SlideOp>,
    pub requests: Vec<SlidesRequest>,
    pub minted: usize,
}

impl SlidesHost for SlidesApp {
    fn slides(&mut self) -> SlidesAccess<'_> {
        SlidesAccess {
            state: &mut self.state,
            deck: &self.deck,
        }
    }

    fn apply(&mut self, op: SlideOp) {
        self.ops.push(op.clone());
        apply(self, &op);
    }

    fn request(&mut self, request: SlidesRequest) {
        self.requests.push(request);
    }
}

pub(crate) fn id(value: &str) -> DocumentNodeId {
    DocumentNodeId::new(value)
}

pub(crate) fn para(value: &str, text: &str) -> DeckParagraph {
    DeckParagraph {
        id: id(value),
        text: text.to_owned(),
    }
}

pub(crate) fn shape(
    value: &str,
    kind: DeckShapeKind,
    frame: DeckFrame,
    lines: &[&str],
) -> DeckShape {
    DeckShape {
        id: id(value),
        kind,
        frame,
        src: None,
        paragraphs: lines
            .iter()
            .enumerate()
            .map(|(i, l)| para(&format!("{value}-p{i}"), l))
            .collect(),
    }
}

pub(crate) const TITLE: DeckFrame = DeckFrame {
    x: 838_200,
    y: 365_125,
    w: 10_515_600,
    h: 1_325_563,
};
pub(crate) const BODY: DeckFrame = DeckFrame {
    x: 838_200,
    y: 1_825_625,
    w: 10_515_600,
    h: 4_351_338,
};
pub(crate) const BOX: DeckFrame = DeckFrame {
    x: SLIDE_WIDTH / 4,
    y: SLIDE_HEIGHT / 3,
    w: SLIDE_WIDTH / 2,
    h: SLIDE_HEIGHT / 6,
};

pub(crate) fn slide(value: &str, title: &str, body: &[&str]) -> DeckSlide {
    DeckSlide {
        id: id(value),
        layout: DeckLayout::TitleAndContent,
        shapes: vec![
            shape(
                &format!("{value}-title"),
                DeckShapeKind::Title,
                TITLE,
                &[title],
            ),
            shape(&format!("{value}-body"), DeckShapeKind::Body, BODY, body),
        ],
        notes: Vec::new(),
    }
}

pub(crate) fn deck() -> SlideDeck {
    let mut second = slide("s2", "Plan", &["Three steps", "One owner"]);
    second.notes = vec!["Pause after the second point.".to_owned()];
    second.shapes.push(DeckShape {
        src: Some("ab12".to_owned()),
        ..shape("s2-image", DeckShapeKind::Image, BOX, &[])
    });
    second.shapes.push(shape(
        "s2-rect",
        DeckShapeKind::Rectangle,
        DeckFrame {
            x: 0,
            y: 0,
            w: SLIDE_WIDTH / 8,
            h: SLIDE_HEIGHT / 8,
        },
        &["Box"],
    ));
    SlideDeck {
        name: "Quarterly review".to_owned(),
        locale: Locale::En,
        editable: true,
        slides: vec![
            slide("s1", "Welcome", &["Agenda"]),
            second,
            DeckSlide {
                layout: DeckLayout::Blank,
                ..slide("s3", "Thanks", &["Questions"])
            },
        ],
        peers: vec![DeckPeer {
            name: "Ana".to_owned(),
            shape: id("s1-body"),
            agent: false,
        }],
    }
}

impl SlidesApp {
    pub(crate) fn new(size: SizeClass, (width, height): (f32, f32)) -> Self {
        Self {
            brand: Embedded::Systemprompt,
            dark: false,
            room: SlidesRoom {
                size,
                width,
                height,
            },
            deck: deck(),
            state: SlidesState::default(),
            ops: Vec::new(),
            requests: Vec::new(),
            minted: 0,
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }

    fn mint(&mut self) -> DocumentNodeId {
        self.minted += 1;
        id(&format!("n{}", self.minted))
    }
}

fn find_shape<'d>(deck: &'d mut SlideDeck, shape: &DocumentNodeId) -> Option<&'d mut DeckShape> {
    deck.slides
        .iter_mut()
        .flat_map(|s| s.shapes.iter_mut())
        .find(|s| &s.id == shape)
}

fn find_para<'d>(
    deck: &'d mut SlideDeck,
    block: &DocumentNodeId,
) -> Option<(&'d mut Vec<DeckParagraph>, usize)> {
    for shape in deck.slides.iter_mut().flat_map(|s| s.shapes.iter_mut()) {
        if let Some(at) = shape.paragraphs.iter().position(|p| &p.id == block) {
            return Some((&mut shape.paragraphs, at));
        }
    }
    None
}

fn slide_at(deck: &SlideDeck, slide: &DocumentNodeId) -> usize {
    deck.slides.iter().position(|s| &s.id == slide).unwrap_or(0)
}

// Why: the fake replica: each edit lands on the deck as core's writes land
// on the replica the host would read back.
fn apply(app: &mut SlidesApp, op: &SlideOp) {
    match op {
        SlideOp::InsertSlide {
            at, title, body, ..
        } => {
            let fresh = app.mint();
            let mut made = slide(fresh.as_str(), title, &[body]);
            made.id = fresh;
            app.deck.slides.insert(*at, made);
        },
        SlideOp::DuplicateSlide { slide: from } => {
            let at = slide_at(&app.deck, from);
            let mut copy = app.deck.slides[at].clone();
            copy.id = app.mint();
            for s in &mut copy.shapes {
                s.id = app.mint();
            }
            app.deck.slides.insert(at + 1, copy);
        },
        SlideOp::DeleteSlide { slide: gone } => app.deck.slides.retain(|s| &s.id != gone),
        SlideOp::MoveSlide { slide: moved, to } => {
            let at = slide_at(&app.deck, moved);
            let taken = app.deck.slides.remove(at);
            app.deck.slides.insert(*to, taken);
        },
        SlideOp::InsertTextBox { slide: on, words } => {
            let fresh = app.mint();
            let at = slide_at(&app.deck, on);
            app.deck.slides[at].shapes.push(shape(
                fresh.as_str(),
                DeckShapeKind::Text,
                BOX,
                &[words],
            ));
        },
        SlideOp::InsertImage {
            slide: on,
            sha256,
            frame,
        } => {
            let fresh = app.mint();
            let at = slide_at(&app.deck, on);
            app.deck.slides[at].shapes.push(DeckShape {
                src: Some(sha256.clone()),
                ..shape(fresh.as_str(), DeckShapeKind::Image, *frame, &[])
            });
        },
        SlideOp::SetFrame { shape: s, frame } => {
            if let Some(found) = find_shape(&mut app.deck, s) {
                found.frame = *frame;
            }
        },
        SlideOp::DeleteShape { shape: gone } => {
            for s in &mut app.deck.slides {
                s.shapes.retain(|x| &x.id != gone);
            }
        },
        _ => text(app, op),
    }
}

fn text(app: &mut SlidesApp, op: &SlideOp) {
    match op {
        SlideOp::ReplaceText { block, range, text } => {
            if let Some((list, at)) = find_para(&mut app.deck, block) {
                let chars: Vec<char> = list[at].text.chars().collect();
                let mut next: String = chars[..range.start].iter().collect();
                next.push_str(text);
                next.extend(&chars[range.end..]);
                list[at].text = next;
            }
        },
        SlideOp::InsertParagraphAfter { after, text } => {
            let fresh = app.mint();
            if let Some((list, at)) = find_para(&mut app.deck, after) {
                list.insert(
                    at + 1,
                    DeckParagraph {
                        id: fresh,
                        text: text.clone(),
                    },
                );
            }
        },
        SlideOp::DeleteParagraph { block } => {
            if let Some((list, at)) = find_para(&mut app.deck, block) {
                list.remove(at);
            }
        },
        _ => {},
    }
}

pub(crate) fn view(app: &SlidesApp, _: &mut Cx<SlidesApp>) -> El {
    let t = app.tokens();
    if app.state.presenting().is_some() {
        return root(
            slides_present::<SlidesApp>(t, &app.deck, &app.state, app.room),
            Vec::new(),
        );
    }
    let mut layer = Vec::new();
    let page = slides_view::<SlidesApp>(t, &app.deck, &app.state, app.room, &mut layer);
    root(page, layer)
}
