//! How a grouped row draws its title: the dense or body face, the ink the
//! row asks for, and whether it wraps to a few lines or is cut at one.

use super::GroupedRow;
use crate::theme::Tokens;
use crate::theme::rune::{El, text};

impl GroupedRow {
    pub(super) fn title_text(&self, t: &Tokens) -> El {
        let title = text(self.title.clone())
            .key("title")
            .font(if self.dense {
                t.kit.ty.ui
            } else {
                t.kit.ty.body
            })
            .color(self.title_ink.unwrap_or(t.phone.text));
        if self.title_lines > 1 {
            title.max_lines(self.title_lines)
        } else {
            title.truncate()
        }
    }
}
