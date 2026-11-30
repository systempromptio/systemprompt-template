//! The body of each sign-in step: its heading, what it says and shows, and
//! its actions, primary first. The view places them; the step decides them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::ConnectionStrip;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::{Dispatch, SignInIntent, SignInModel, SignInProblem, SignInStage, strings};
use crate::governance::touch_height;

pub(super) struct Step {
    pub heading: String,
    pub body: Vec<El>,
    pub actions: Vec<El>,
}

pub(super) fn words(t: &Tokens, size: SizeClass, key: &str, words: impl Into<String>) -> El {
    typography::body(t, size, words.into())
        .key(key.to_owned())
        .wrap()
        .w_full()
}

// Why: what every step builder shares: the tokens, the size class and
// where intents go.
pub(super) struct StepCx<'a, S> {
    pub t: &'a Tokens,
    pub size: SizeClass,
    pub send: Dispatch<S>,
}

impl<S> Clone for StepCx<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for StepCx<'_, S> {}

// Why: at Regular an action is as wide as its label, as in a native
// dialog; at Compact it spans the page as a touch target.
pub(super) fn fit(size: SizeClass, el: El) -> El {
    if size.is_compact() { el.w_full() } else { el }
}

pub(super) fn button<S: 'static>(
    c: StepCx<'_, S>,
    key: &str,
    label: &str,
    kind: ButtonKind,
    intent: SignInIntent,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    fit(
        size,
        ButtonProps::new(key.to_owned(), label.to_owned())
            .kind(kind)
            .view(t, move |state: &mut S| send(state, intent.clone()))
            .min_h(touch_height(t, size)),
    )
}

fn known<S: 'static>(c: StepCx<'_, S>, model: &SignInModel<'_>) -> Option<El> {
    let (t, size, send) = (c.t, c.size, c.send);
    if model.known.is_empty() {
        return None;
    }
    let rows = model.known.iter().map(|k| {
        let id = k.id.clone();
        ListRow::new(format!("known-{}", k.id.as_str()), k.name.clone())
            .subtitle(k.host.clone())
            .on_press(move |state: &mut S| send(state, SignInIntent::ChooseInstance(id.clone())))
            .build(t)
            .min_h(touch_height(t, size))
    });
    Some(
        col()
            .key("known-instances")
            .role("listbox")
            .label(strings::KNOWN)
            .w_full()
            .gap(t.layout.space.xxs)
            .child(typography::meta(t, size, strings::KNOWN).key("known-title"))
            .children(rows),
    )
}

fn instance<S: 'static>(
    c: StepCx<'_, S>,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    checking: bool,
    problem: Option<super::AddressProblem>,
) -> Step {
    let (t, size, send) = (c.t, c.size, c.send);
    let field = TextFieldProps::new("address", strings::ADDRESS)
        .placeholder(
            model
                .default_instance
                .map_or_else(|| strings::ADDRESS_HINT.to_owned(), strings::default_hint),
        )
        .hint(strings::ADDRESS_HELP)
        .error(problem.map(|p| strings::address_problem(p).to_owned()))
        .disabled(checking)
        .view(t, model.address, address);
    let mut body = vec![words(t, size, "step-body", strings::INSTANCE_BODY), field];
    body.extend(known(c, model));
    let label = if checking {
        strings::CHECKING
    } else {
        strings::CONTINUE
    };
    let primary = fit(
        size,
        ButtonProps::new("submit-address", label)
            .kind(ButtonKind::Primary)
            .busy(checking)
            .disabled(checking)
            .view(t, move |state: &mut S| {
                send(state, SignInIntent::SubmitAddress)
            })
            .min_h(touch_height(t, size)),
    );
    Step {
        heading: strings::INSTANCE.to_owned(),
        body,
        actions: vec![
            primary,
            button(
                c,
                "back",
                strings::BACK,
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

// Why: a failure keeps the step's heading and says itself quietly: a muted
// mark, its title, then the cause and the next step in meta text, no toned
// box, since the step's own actions below are the way on. No connection is
// the one connection strip, since the gate has no frame to draw it.
fn problem<S: 'static>(c: StepCx<'_, S>, problem: &SignInProblem) -> Step {
    let (t, size) = (c.t, c.size);
    let (title, cause, next) = strings::problem(problem);
    let body = if *problem == SignInProblem::Offline {
        ConnectionStrip::new(format!("{cause}. {next}"))
            .size_class(size)
            .build(t)
    } else {
        quiet_notice(t, size, title, &format!("{cause}. {next}"))
    };
    Step {
        heading: strings::FLOW.to_owned(),
        body: vec![body],
        actions: vec![
            button(
                c,
                "retry",
                strings::RETRY,
                ButtonKind::Primary,
                SignInIntent::Retry,
            ),
            button(
                c,
                "other-instance",
                strings::OTHER,
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

fn quiet_notice(t: &Tokens, size: SizeClass, title: &str, said: &str) -> El {
    let s = &t.layout.space;
    row()
        .key("problem")
        .role("alert")
        .label(title.to_owned())
        .description(said.to_owned())
        .live_region(LiveRegion::Assertive)
        .w_full()
        .gap(s.sm)
        .child(
            icon(&glyphs::CIRCLE_X, t.icons.sm)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(s.xxs)
                .child(
                    typography::body(t, size, title.to_owned())
                        .key("title")
                        .wrap()
                        .w_full()
                        .a11y_hidden(),
                )
                .child(
                    typography::meta(t, size, said.to_owned())
                        .key("said")
                        .wrap()
                        .w_full()
                        .a11y_hidden(),
                ),
        )
}

pub(super) fn step<S: 'static>(
    t: &Tokens,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    size: SizeClass,
    send: Dispatch<S>,
) -> Step {
    let c = StepCx { t, size, send };
    match &model.stage {
        SignInStage::Welcome => Step {
            heading: strings::WELCOME.to_owned(),
            body: vec![words(t, size, "step-body", strings::WELCOME_BODY)],
            actions: vec![button(
                c,
                "begin",
                strings::BEGIN,
                ButtonKind::Primary,
                SignInIntent::Begin,
            )],
        },
        SignInStage::Instance { checking, problem } => {
            instance(c, model, address, *checking, *problem)
        },
        SignInStage::Browser {
            instance,
            waiting,
            code,
        } => super::browser::browser(c, instance, *waiting, code.as_deref()),
        SignInStage::Success { instance } => Step {
            heading: strings::SUCCESS.to_owned(),
            body: vec![
                words(t, size, "step-body", strings::success_body(instance))
                    .live_region(LiveRegion::Polite),
            ],
            actions: vec![button(
                c,
                "continue",
                strings::OPEN_APP,
                ButtonKind::Primary,
                SignInIntent::Continue,
            )],
        },
        SignInStage::Problem(p) => problem(c, p),
        SignInStage::Restoring { instance } => super::hold::restoring(c, instance),
        SignInStage::Managed { address, checking } => super::paths::managed(c, address, *checking),
        SignInStage::BelowMinimum {
            running,
            floor,
            update,
        } => super::hold::below_minimum(c, running, floor, *update),
        SignInStage::Options {
            instance,
            paths,
            notice,
        } => super::paths::options(c, instance, paths, *notice),
        SignInStage::Pairing { step, fault, .. } => {
            super::paths::pairing(c, model, address, *step, *fault)
        },
        SignInStage::KeyTrust {
            instance,
            offered,
            pinned,
        } => super::hold::key_trust(c, instance, offered, pinned.as_deref()),
        SignInStage::Sync { instance, hold } => super::hold::sync(c, instance, hold),
    }
}
