//! The `DynWork` port's search snippet: a match in running text, a long text
//! cut around its first match, and an empty text.

use systemprompt_ui_components::snippet::Snippet;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Story, page};

const NOTE: &str = "The plan went out on Monday. Every brain note written since then is \
                    indexed overnight, so a search finds it the next morning.";

fn snippet(t: &Tokens, text: &str, length: usize) -> El {
    page(
        t,
        Snippet::new("snippet", text, "brain note")
            .length(length)
            .build(t),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "snippet/match",
        "Snippet",
        "snippet",
        "Each match highlighted inside the running text.",
        |t, _| snippet(t, NOTE, 200)
    ),
    story!(
        "snippet/cut",
        "Snippet, cut",
        "snippet",
        "A long text cut from the sentence holding the first match, with ellipses.",
        |t, _| snippet(t, NOTE, 60)
    ),
    story!(
        "snippet/empty",
        "Snippet, empty",
        "snippet",
        "An empty text says there is no preview.",
        |t, _| snippet(t, "", 200)
    ),
];
