//! How a host draws an artifact card inline in place of the card that opens
//! its page.

use std::rc::Rc;

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::conversation::model::ArtifactCard;

use super::transcript::TranscriptLook;

#[derive(Clone)]
pub struct ArtifactDraw(pub Rc<DrawCard>);

pub type DrawCard = dyn Fn(&Tokens, SizeClass, &ArtifactCard) -> Option<El>;

impl std::fmt::Debug for ArtifactDraw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtifactDraw").finish_non_exhaustive()
    }
}

pub(super) fn inline<P>(look: &TranscriptLook<P>, t: &Tokens, made: &ArtifactCard) -> Option<El> {
    look.artifact
        .as_ref()
        .and_then(|draw| (draw.0)(t, look.size, made))
}
