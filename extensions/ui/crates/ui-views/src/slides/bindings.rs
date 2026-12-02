//! Every deck intent on a key or in the command palette, in the table shape
//! the transcript's uses. An intent on one slide or shape takes the focused
//! row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::SlidesIntent;
use super::words::SlidesWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for SlidesIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn slides_bindings(locale: Locale) -> Vec<Binding<SlidesIntent>> {
    let mut out = vec![
        palette(SlidesIntent::PickSlide, W::CmdPick.text(locale)),
        chord(SlidesIntent::PreviousSlide, "PageUp"),
        palette(SlidesIntent::PreviousSlide, W::CmdPrevious.text(locale)),
        chord(SlidesIntent::NextSlide, "PageDown"),
        palette(SlidesIntent::NextSlide, W::CmdNext.text(locale)),
        chord(SlidesIntent::FirstSlide, "Mod+Home"),
        palette(SlidesIntent::FirstSlide, W::CmdFirst.text(locale)),
        chord(SlidesIntent::LastSlide, "Mod+End"),
        palette(SlidesIntent::LastSlide, W::CmdLast.text(locale)),
        chord(SlidesIntent::AddSlide, "Mod+M"),
        palette(SlidesIntent::AddSlide, W::CmdAdd.text(locale)),
        chord(SlidesIntent::DuplicateSlide, "Mod+D"),
        palette(SlidesIntent::DuplicateSlide, W::CmdDuplicate.text(locale)),
        palette(SlidesIntent::DeleteSlide, W::CmdDelete.text(locale)),
        chord(SlidesIntent::MoveSlideEarlier, "Alt+Up"),
        palette(SlidesIntent::MoveSlideEarlier, W::CmdEarlier.text(locale)),
        chord(SlidesIntent::MoveSlideLater, "Alt+Down"),
        palette(SlidesIntent::MoveSlideLater, W::CmdLater.text(locale)),
    ];
    out.extend(shape_bindings(locale));
    out
}

fn shape_bindings(locale: Locale) -> Vec<Binding<SlidesIntent>> {
    vec![
        palette(SlidesIntent::AddTextBox, W::CmdText.text(locale)),
        palette(SlidesIntent::AddImage, W::CmdImage.text(locale)),
        palette(SlidesIntent::SelectShape, W::CmdSelect.text(locale)),
        chord(SlidesIntent::NextShape, "Mod+Alt+Right"),
        palette(SlidesIntent::NextShape, W::CmdNextShape.text(locale)),
        chord(SlidesIntent::ClearSelection, "Escape"),
        palette(SlidesIntent::ClearSelection, W::CmdClear.text(locale)),
        chord(SlidesIntent::EditText, "Enter"),
        palette(SlidesIntent::EditText, W::CmdEdit.text(locale)),
        chord(SlidesIntent::DeleteShape, "Delete"),
        palette(SlidesIntent::DeleteShape, W::CmdDeleteShape.text(locale)),
        chord(SlidesIntent::Present, "F5"),
        palette(SlidesIntent::Present, W::CmdPresent.text(locale)),
        chord(SlidesIntent::ExitPresent, "Escape"),
        palette(SlidesIntent::ExitPresent, W::CmdExit.text(locale)),
    ]
}
