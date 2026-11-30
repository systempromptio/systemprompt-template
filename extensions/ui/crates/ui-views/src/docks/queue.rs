//! The requests behind the head (counted in the dock's heading): each
//! waiting request as a row that brings it forward, moving up on the reflow
//! token as the head resolves.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::{motion, typography};

use super::{DockHost, DockIntent, DockRequest, DockState, strings};
use crate::transcript::RowRef;

// Why: how many waiting requests are listed as rows under the count.
const NAMED: usize = 3;

pub(super) fn title(request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(a) => a.request.title.trim().to_owned(),
        DockRequest::Question(q) => q
            .current()
            .map(|x| x.question.trim().to_owned())
            .unwrap_or_default(),
    }
}

// Why: a waiting request is one pressable line (its title, then whether it
// is an approval or a question); at Compact the line is a touch target.
fn waiting_row<S: 'static>(
    t: &Tokens,
    request: &DockRequest,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let call = request.call().to_owned();
    let send = host.send;
    let pressed = RowRef(call.clone());
    let title = title(request);
    let mut el = row()
        .key(format!("dock-next-{call}"))
        .role("button")
        .label(strings::bring(&title))
        .focusable(true)
        .w_full()
        .gap(s.sm)
        .px(s.xs)
        .center_y()
        .radius(k.radius.sm)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, DockIntent::BringForward(pressed.clone())))
        .child(
            typography::body(t, size, title)
                .truncate()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
        .child(
            typography::meta(
                t,
                size,
                strings::kind(matches!(request, DockRequest::Approval(_))),
            )
            .a11y_hidden(),
        );
    if size.is_compact() {
        el = el.min_h(crate::frame::hit_target(t, size));
    }
    motion::reflow(t, motion::pressable(t, el))
}

pub(super) fn queue<S: 'static>(
    t: &Tokens,
    state: &DockState,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let s = &t.layout.space;
    let behind = state.waiting();
    let mut el = col()
        .key("dock-queue")
        .role("list")
        .label(strings::WAITING)
        .w_full()
        .gap(s.xxs)
        .token_motion(t.motion.reflow)
        .children(
            state
                .requests
                .iter()
                .skip(1)
                .take(NAMED)
                .map(|r| waiting_row(t, r, size, host)),
        );
    if behind > NAMED {
        el = el.child(motion::reflow(
            t,
            typography::meta(t, size, strings::and_more(behind - NAMED)).key("dock-queue-more"),
        ));
    }
    el
}
