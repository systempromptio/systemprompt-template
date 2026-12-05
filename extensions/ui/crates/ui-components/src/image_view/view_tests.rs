//! The image view as drawn: its role and name, its keys and each state's
//! words.

use super::{ImageState, ImageView};
use crate::locale::Locale;
use crate::row_editor::harness::{element, field, find, node, runtime, tokens};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El};

struct State {
    image: ImageState,
    locale: Locale,
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    ImageView::new("img", "Requests by day")
        .caption("Last week")
        .state(state.image)
        .build(tokens(), SizeClass::Regular, state.locale)
}

// JSON: the accessibility tree as the runtime serialises it.
fn tree_of(image: ImageState, locale: Locale) -> serde_json::Value {
    runtime(State { image, locale }, view).accessibility_json()
}

#[test]
fn the_frame_is_an_image_named_by_its_alt_text() {
    let tree = tree_of(
        ImageState::Ready {
            width: 800,
            height: 600,
        },
        Locale::En,
    );
    assert_eq!(
        field(node(&tree, "img"), "name"),
        Some("Requests by day"),
        "{tree:#}"
    );
}

#[test]
fn a_ready_picture_draws_its_alt_text_and_caption() {
    let rt = runtime(
        State {
            image: ImageState::Ready {
                width: 800,
                height: 600,
            },
            locale: Locale::En,
        },
        view,
    );
    assert!(element(&rt, "img-alt").is_some());
    assert!(element(&rt, "img-caption").is_some());
    assert!(find(&rt.accessibility_json(), "img-caption").is_some());
}

#[test]
fn each_other_state_says_so_in_the_locale() {
    let loading = tree_of(ImageState::Loading, Locale::En);
    assert_eq!(
        field(node(&loading, "img-state"), "name"),
        Some("Loading image")
    );
    let failed = tree_of(ImageState::Failed, Locale::Es);
    assert_eq!(
        field(node(&failed, "img-state"), "name"),
        Some("No se pudo cargar la imagen")
    );
    let withheld = tree_of(ImageState::Withheld, Locale::Nl);
    assert_eq!(
        field(node(&withheld, "img-state"), "name"),
        Some("Afbeeldingen worden hier nog niet getoond")
    );
}
