//! The body of each sign-in step: its heading, what it says and shows, and
//! its actions, primary first. The view places them; the step decides them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, fit};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::ConnectionStrip;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Icon, InputMode, LiveRegion, TextEdit, col, el, icon, row,
};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::{glyphs as marks, motion, typography};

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

// Why: a saved instance's leading tile: the instance glyph in the muted
// icon ink on a small rounded fill, so the list reads as places, not text.
fn tile(t: &Tokens) -> El {
    let side = t.icons.lg;
    el().key("instance-tile")
        .size(side, side)
        .radius(t.layout.control_radius)
        .fill(t.kit.c.layer_02)
        .center()
        .a11y_hidden()
        .child(icon(&marks::INSTANCE, t.icons.sm).color(t.kit.c.icon_muted))
}

// Why: the instance a step is about, at its head: the tile and the name
// its saved row drew, so a chosen row flies here once (section 4.1).
pub(super) fn instance_head(t: &Tokens, size: SizeClass, name: &str) -> El {
    let line = row()
        .key("instance-head")
        .gap(t.layout.space.sm)
        .center_y()
        .child(tile(t))
        .child(
            typography::body_strong(t, size, name.to_owned())
                .key("instance-name")
                .truncate(),
        );
    motion::connected_instance(t, line, "head", name)
}

fn known<S: 'static>(c: StepCx<'_, S>, model: &SignInModel<'_>) -> Option<El> {
    let (t, size, send) = (c.t, c.size, c.send);
    if model.known.is_empty() {
        return None;
    }
    let rows = model.known.iter().map(|k| {
        let id = k.id.clone();
        let row = ListRow::new(format!("known-{}", k.id.as_str()), k.name.clone())
            .subtitle(k.host.clone())
            .subtitle_middle()
            .leading(tile(t))
            .flush()
            .on_press(move |state: &mut S| send(state, SignInIntent::ChooseInstance(id.clone())))
            .build(t)
            .min_h(touch_height(t, size));
        // Why: keyed by the instance's name, the one thing the step that
        // follows also knows it by.
        motion::connected_instance(t, row, "row", &k.name).w_full()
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
        .view_with(t, model.address, address, |input| {
            input
                .input_mode(InputMode::Url)
                .on_submit(move |state: &mut S, _| send(state, SignInIntent::SubmitAddress))
        });
    let mut body = vec![field];
    body.extend(known(c, model));
    let label = if checking {
        strings::CHECKING
    } else {
        strings::CONTINUE
    };
    let primary = fit(
        size,
        // Why: Return in the field submits through its own on_submit, which
        // takes Return before the default button sees it; anywhere else on
        // the step Return presses this, so it fires once either way.
        ButtonProps::new("submit-address", label)
            .kind(ButtonKind::Primary)
            .default_action()
            .tooltip(strings::CONTINUE, strings::SUBMIT_KEYS)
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
    let incompatible = *problem == SignInProblem::Incompatible;
    let body = if *problem == SignInProblem::Offline {
        ConnectionStrip::new(format!("{cause}. {next}"))
            .size_class(size)
            .build(t)
    } else {
        let glyph = if incompatible {
            &marks::UPDATE
        } else {
            &glyphs::CIRCLE_X
        };
        quiet_notice(t, size, glyph, title, &format!("{cause}. {next}"))
    };
    // Why: trying again cannot cure a version the instance refuses, so an
    // incompatible instance leads with another instance and only offers a
    // second look; every other failure leads with trying again.
    let actions = if incompatible {
        vec![
            button(
                c,
                "other-instance",
                strings::OTHER,
                ButtonKind::Primary,
                SignInIntent::Back,
            ),
            button(
                c,
                "retry",
                strings::CHECK_AGAIN,
                ButtonKind::Secondary,
                SignInIntent::Retry,
            ),
        ]
    } else {
        vec![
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
        ]
    };
    Step {
        heading: strings::FLOW.to_owned(),
        body: vec![body],
        actions,
    }
}

fn quiet_notice(t: &Tokens, size: SizeClass, glyph: &'static Icon, title: &str, said: &str) -> El {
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
            icon(glyph, t.icons.sm)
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
        SignInStage::Updating { percent } => super::hold::updating(c, *percent),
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
