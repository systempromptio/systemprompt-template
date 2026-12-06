//! The gallery's views: the window (a story list beside the stage) and the
//! stage alone, which headless captures and the tour render.

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{Cx, El, col, row};
use systemprompt_ui_components::theme::{Tokens, UiTheme};

use crate::all;
use crate::story::{Gallery, page};

pub const TITLE: &str = "Enterprise Demo gallery";

fn tokens(s: &Gallery, cx: &Cx<Gallery>) -> &'static Tokens {
    UiTheme::embedded(s.brand).tokens(cx.system_dark())
}

// Why: every story starts from the headless environment, opaque and
// still; a story that shows a material or an effect sets its own, and it
// must not leak into the next story drawn on the same thread.
fn stage(t: &'static Tokens, s: &Gallery) -> El {
    environment::set(Environment::default());
    s.story.and_then(|i| all().get(i)).map_or_else(
        || {
            page(
                t,
                EmptyState::new("no-story", "Choose a story from the list").build(t),
            )
        },
        |story| (story.view)(story.size.tokens(t), s),
    )
}

pub fn stage_view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    stage(tokens(s, cx), s)
}

#[expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")]
pub fn view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    let t = tokens(s, cx);
    if !s.browsing {
        return stage(t, s);
    }
    let list = all().iter().enumerate().fold(
        ScrollArea::new("stories").label("Stories"),
        |list, (i, story)| {
            list.child(
                ListRow::new(format!("story-{i}"), story.title)
                    .subtitle(story.id)
                    .selected(s.story == Some(i))
                    .on_press(move |g: &mut Gallery| g.show(i))
                    .build(t),
            )
        },
    );
    row()
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .child(
            col()
                .w(t.layout.row_tall * 7.0)
                .h_full()
                .role("listbox")
                .label("Stories")
                .child(list.build(t)),
        )
        .child(col().w_full().h_full().child(stage(t, s)))
}
