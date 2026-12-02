//! The sign-in surface. At Compact the flow is the page: the brand mark
//! over the step, the actions spanning it as touch targets and following
//! the copy, and while the keyboard is up sitting at the foot above it and
//! the safe area. At Regular and Wide it is the splash (see `splash`): the
//! brand panel on the leading side and the step in a narrow column on the
//! trailing side. Either way a step's body changes in place, the new one
//! cross-fading over the old on `fast`, with no travel.

use super::strings::SignInWords as W;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::{motion, typography};

use super::steps::{Step, step};
use super::{Dispatch, SignInModel};

pub const SIGNIN_KEY: &str = "signin";
pub const STEP_HEADING: &str = "signin-heading";

// Why: the mark at twice the icon scale's large step, so it reads as the
// brand rather than as a control.
const MARK_SCALE: f32 = 2.0;

fn heading(t: &Tokens, size: SizeClass, words: String) -> El {
    typography::page_title(t, size, words.clone())
        .key(STEP_HEADING)
        .role("heading")
        .label(words)
        .level(1)
        .focusable(true)
        .wrap()
        .w_full()
}

fn compact(t: &Tokens, model: &SignInModel<'_>, content: El, actions: Vec<El>) -> El {
    let s = &t.layout.space;
    let id = model.stage.id();
    let typing = model.insets.keyboard > 0.0;
    let mark = brand_mark(t, "signin-mark", t.icons.lg * MARK_SCALE);
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(s.lg)
        .child(mark)
        .child(content);
    let buttons = col()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .gap(s.xs)
        .children(actions);
    let lift = model.insets.keyboard.max(model.insets.safe_bottom);
    let page = col()
        .key(SIGNIN_KEY)
        .role("main")
        .label(W::Flow.text(model.locale))
        .w_full()
        .h_full()
        .px(s.md)
        .pt(s.xl)
        .pb(lift + s.md)
        .gap(s.xl)
        .fill(t.kit.c.layer_01)
        .child(top)
        .child(buttons);
    // Why: while typing the actions ride above the keyboard; otherwise
    // they follow the copy they act on.
    if typing { page.justify_between() } else { page }
}

pub fn sign_in<S: 'static>(
    t: &Tokens,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let id = model.stage.id();
    let Step {
        heading: title,
        body,
        actions,
    } = step(t, model, address, size, send);
    let content = motion::step_swap(
        t,
        col()
            .key(format!("signin-step-{id}"))
            .w_full()
            .gap(t.layout.space.md)
            .child(motion::still(heading(t, size, title)))
            .children(body.into_iter().map(motion::still)),
    );
    if size.is_compact() {
        compact(t, model, content, actions)
    } else {
        super::splash::split(t, model, content, actions, size)
    }
}
