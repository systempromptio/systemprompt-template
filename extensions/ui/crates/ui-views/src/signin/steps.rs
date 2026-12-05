//! The body of each sign-in step: its heading, what it says and shows, and
//! its actions, primary first. The view places them; the step decides them.

use super::strings::SignInWords as W;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, fit};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, InputMode, LiveRegion, TextEdit, col, el, icon, row,
};
use systemprompt_ui_components::{glyphs as marks, motion, typography};

use super::{Dispatch, SignInIntent, SignInModel, SignInStage, strings};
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
    pub locale: Locale,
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
            .label(W::Known.text(c.locale))
            .w_full()
            .gap(t.layout.space.xxs)
            .child(typography::meta(t, size, W::Known.text(c.locale)).key("known-title"))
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
    let field = TextFieldProps::new("address", W::Address.text(c.locale))
        .placeholder(
            model
                .default_instance
                .map_or_else(|| strings::ADDRESS_HINT.to_owned(), strings::default_hint),
        )
        .hint(W::AddressHelp.text(c.locale))
        .error(problem.map(|p| strings::address_problem(p).text(c.locale).to_owned()))
        .disabled(checking)
        .view_with(t, model.address, address, |input| {
            input
                .input_mode(InputMode::Url)
                .on_submit(move |state: &mut S, _| send(state, SignInIntent::SubmitAddress))
        });
    let mut body = vec![field];
    body.extend(known(c, model));
    let label = if checking {
        W::Checking.text(c.locale)
    } else {
        W::Continue.text(c.locale)
    };
    let primary = fit(
        size,
        // Why: Return in the field submits through its own on_submit, which
        // takes Return before the default button sees it; anywhere else on
        // the step Return presses this, so it fires once either way.
        ButtonProps::new("submit-address", label)
            .kind(ButtonKind::Primary)
            .default_action()
            .tooltip(W::Continue.text(c.locale), strings::SUBMIT_KEYS)
            .busy(checking)
            .disabled(checking)
            .view(t, move |state: &mut S| {
                send(state, SignInIntent::SubmitAddress);
            })
            .min_h(touch_height(t, size)),
    );
    Step {
        heading: W::Instance.text(c.locale).to_owned(),
        body,
        actions: vec![
            primary,
            button(
                c,
                "back",
                W::Back.text(c.locale),
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ],
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn step<S: 'static>(
    t: &Tokens,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    size: SizeClass,
    send: Dispatch<S>,
) -> Step {
    let c = StepCx {
        t,
        size,
        send,
        locale: model.locale,
    };
    match &model.stage {
        SignInStage::Welcome => Step {
            heading: W::Welcome.text(c.locale).to_owned(),
            body: vec![words(t, size, "step-body", W::WelcomeBody.text(c.locale))],
            actions: vec![button(
                c,
                "begin",
                W::Begin.text(c.locale),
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
            heading: W::Success.text(c.locale).to_owned(),
            body: vec![
                words(
                    t,
                    size,
                    "step-body",
                    strings::say(c.locale, W::SuccessBody, "instance", instance),
                )
                .live_region(LiveRegion::Polite),
            ],
            actions: vec![button(
                c,
                "continue",
                W::OpenApp.text(c.locale),
                ButtonKind::Primary,
                SignInIntent::Continue,
            )],
        },
        SignInStage::Problem(p) => super::problem::problem(c, p),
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
        SignInStage::Choose {
            instances,
            selected,
        } => super::choose::choose(c, instances, selected.as_ref()),
        SignInStage::Finalizing { synced, total } => super::choose::finalizing(c, *synced, *total),
    }
}
