//! The deck between core's replica and the deck view: slides read into a
//! typed deck, and each slide op written into the replica.

use systemprompt_drive::collab::deck::{LiveShape, LiveShapeKind, LiveSlide, ShapeFrame};
use systemprompt_drive::collab::{LiveModelError, LiveReplica};
use systemprompt_ui_views::slides::{
    DeckFrame, DeckLayout, DeckParagraph, DeckShape, DeckShapeKind, DeckSlide, SlideOp,
};

#[must_use]
pub fn slides(replica: &LiveReplica) -> Vec<DeckSlide> {
    replica.read_deck().into_iter().map(slide).collect()
}

fn slide(slide: LiveSlide) -> DeckSlide {
    DeckSlide {
        id: slide.id,
        layout: DeckLayout::from_name(slide.layout.as_deref()),
        shapes: slide.shapes.into_iter().map(shape).collect(),
        notes: Vec::new(),
    }
}

fn shape(shape: LiveShape) -> DeckShape {
    let kind = match shape.kind {
        LiveShapeKind::Title => DeckShapeKind::Title,
        LiveShapeKind::Body => DeckShapeKind::Body,
        LiveShapeKind::Text => DeckShapeKind::Text,
        LiveShapeKind::Table => DeckShapeKind::Table,
        LiveShapeKind::Image => DeckShapeKind::Image,
        LiveShapeKind::Other(name) => DeckShapeKind::from_name(&name),
    };
    let f = shape.frame;
    DeckShape {
        id: shape.id,
        kind,
        frame: DeckFrame {
            x: f.x,
            y: f.y,
            w: f.w,
            h: f.h,
        },
        src: shape.src,
        paragraphs: shape
            .paragraphs
            .iter()
            .map(|block| DeckParagraph {
                id: block.id.clone(),
                text: block.text(),
            })
            .collect(),
    }
}

const fn frame(f: DeckFrame) -> ShapeFrame {
    ShapeFrame {
        x: f.x,
        y: f.y,
        w: f.w,
        h: f.h,
    }
}

pub fn write(replica: &mut LiveReplica, op: &SlideOp) -> Result<(), LiveModelError> {
    match op {
        SlideOp::InsertSlide { at, title, body } => {
            replica.insert_slide(*at, title, body).map(drop)
        },
        SlideOp::DuplicateSlide { slide } => replica.duplicate_slide(slide).map(drop),
        SlideOp::DeleteSlide { slide } => replica.delete_slide(slide),
        SlideOp::MoveSlide { slide, to } => replica.move_slide(slide, *to),
        SlideOp::InsertTextBox { slide, words } => replica.insert_text_box(slide, words).map(drop),
        SlideOp::InsertImage {
            slide,
            sha256,
            frame: at,
        } => replica.insert_image(slide, sha256, frame(*at)).map(drop),
        SlideOp::SetFrame { shape, frame: at } => replica.set_frame(shape, frame(*at)),
        SlideOp::DeleteShape { shape } => replica.delete_shape(shape),
        SlideOp::ReplaceText { block, range, text } => {
            replica.delete_text(block, range.clone())?;
            replica.insert_text(block, range.start, text)
        },
        SlideOp::InsertParagraphAfter { after, text } => {
            let end = replica.read_block(after).map_or(0, |block| block.len());
            let fresh = replica.split_block(after, end)?;
            replica.insert_text(&fresh, 0, text)
        },
        SlideOp::DeleteParagraph { block } => replica.delete_block(block),
    }
}
