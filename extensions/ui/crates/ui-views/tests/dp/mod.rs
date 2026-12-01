// Shared by the dock and picker tests: a host holding the session's
// transcript and composer with the docks and a picker over them, the
// conversation fixture the transcript tests use, and the checks every state
// runs.

#[path = "../conv/fixture.rs"]
#[allow(
    dead_code,
    reason = "the fixture is shared with the transcript tests, which use the rest"
)]
pub mod fixture;

use systemprompt_screens::run::{ModelCost, ModelProvider, ModelSpec, Protocol, Supports};
use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, col,
};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerState, Placement, composer,
};
use systemprompt_ui_views::docks::{DockHost, DockIntent, DockRequest, DockState, slot_view};
use systemprompt_ui_views::pickers::{
    PickerHost, PickerIntent, PickerKind, PickerList, PickerParts, PickerState, model_items, picker,
};
use systemprompt_ui_views::transcript::{
    TranscriptHost, TranscriptIntent, TranscriptState, transcript,
};


pub const BRAND: Embedded = Embedded::Systemprompt;
pub const PHONE: (f32, f32) = (390.0, 844.0);
pub const DESKTOP: (f32, f32) = (1280.0, 800.0);
pub const REGULAR: (f32, f32) = (1024.0, 768.0);
pub const WIDE: (f32, f32) = (1600.0, 960.0);
pub const MODEL_CHIP: &str = "model-chip";

pub struct DpHost {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub width: f32,
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub dock: DockState,
    pub picker: PickerState,
    pub list: PickerList,
    pub d_intents: Vec<DockIntent>,
    pub p_intents: Vec<PickerIntent>,
    pub c_intents: Vec<ComposerIntent>,
}

// Two providers and a model with none: Anthropic by its catalog id,
// OpenAI under the instance's own name, and a local model in "Other".
pub fn models() -> Vec<ModelSpec> {
    let by = |id: &str, name: Option<&str>| {
        Some(ModelProvider {
            id: id.into(),
            name: name.map(str::to_owned),
        })
    };
    let spec = |id: &str, name: &str, context: u32, output: u32| ModelSpec {
        provider: by("anthropic", None),
        id: id.to_owned(),
        name: name.to_owned(),
        protocol: Protocol::Messages,
        context_window: context,
        max_output: output,
        supports: Default::default(),
        cost: None,
    };
    vec![
        ModelSpec {
            supports: Supports {
                images: true,
                reasoning: true,
                ..Supports::default()
            },
            ..spec("claude-sonnet", "Claude Sonnet", 200_000, 64_000)
        },
        spec("claude-opus", "Claude Opus", 200_000, 32_000),
        ModelSpec {
            provider: by("openai", Some("Open AI Platform")),
            protocol: Protocol::ChatCompletions,
            ..spec("gpt-mini", "GPT Mini", 128_000, 16_000)
        },
        spec("claude-haiku", "Claude Haiku", 200_000, 8_000),
        ModelSpec {
            provider: None,
            protocol: Protocol::ChatCompletions,
            cost: Some(ModelCost::default()),
            ..spec("local-qwen", "Local Qwen", 32_000, 4_000)
        },
    ]
}

impl DpHost {
    pub fn new(brand: Embedded, dark: bool, size: (f32, f32)) -> Self {
        Self {
            brand,
            dark,
            size: SizeClass::from_width(size.0),
            width: size.0,
            transcript: fixture::ready(),
            composer: ComposerState {
                model: Some("claude-sonnet".to_owned()),
                ..ComposerState::default()
            },
            dock: DockState::default(),
            picker: PickerState::default(),
            list: PickerList::Ready(model_items(
                &models(),
                Some("claude-sonnet"),
                &["claude-opus".to_owned()],
            )),
            d_intents: Vec::new(),
            p_intents: Vec::new(),
            c_intents: Vec::new(),
        }
    }

    pub fn tokens(&self) -> &'static Tokens {
        UiTheme::embedded(self.brand).tokens(self.dark)
    }
}

// The host's side of a dock intent: the docks draw it, and the
// transcript's held set is written again from them, never kept apart.
pub fn apply_d(host: &mut DpHost, intent: DockIntent) {
    host.dock.apply(&intent);
    host.d_intents.push(intent);
    sync_held(host);
}

pub fn sync_held(host: &mut DpHost) {
    let held = host
        .dock
        .requests()
        .iter()
        .filter_map(|r| match r {
            DockRequest::Approval(a) => Some(a.call.clone()),
            DockRequest::Question(q) => Some(q.call.clone()),
            DockRequest::Review(_) | DockRequest::Notice(_) => None,
        })
        .collect();
    host.transcript.set_held(held);
}

// The waiting line on a held call brings its request forward in the
// composer's place and focuses it.
fn apply_t(host: &mut DpHost, intent: TranscriptIntent) {
    if let TranscriptIntent::FocusHeld(row) = &intent {
        apply_d(host, DockIntent::BringForward(row.clone()));
        apply_d(host, DockIntent::FocusDock);
    }
    host.transcript.apply(&intent);
}

pub fn apply_p(host: &mut DpHost, intent: PickerIntent) {
    if let PickerIntent::Choose(id) = &intent {
        host.composer.model = Some(id.0.clone());
        if let PickerList::Ready(items) = &mut host.list {
            for item in items.iter_mut() {
                item.current = item.id == id.0;
            }
        }
    }
    host.p_intents.push(intent);
}

// The host's keymap: the composer's model chip opens the model picker.
fn apply_c(host: &mut DpHost, intent: ComposerIntent) {
    if intent == ComposerIntent::PickModel {
        host.picker.open(PickerKind::Model, MODEL_CHIP);
    }
    host.c_intents.push(intent);
}

pub const D_HOST: DockHost<DpHost> = DockHost {
    state: |h| &mut h.dock,
    send: apply_d,
};

pub const P_HOST: PickerHost<DpHost> = PickerHost {
    state: |h| &mut h.picker,
    send: apply_p,
};

const T_HOST: TranscriptHost<DpHost> = TranscriptHost {
    read: |h| &h.transcript,
    write: |h| &mut h.transcript,
    send: apply_t,
};

const C_HOST: ComposerHost<DpHost> = ComposerHost {
    state: |h| &mut h.composer,
    send: apply_c,
    offers: systemprompt_ui_views::composer::ComposerOffers::ALL,
};

pub fn dp_view(host: &DpHost, _: &mut Cx<DpHost>) -> El {
    let t = host.tokens();
    let docked = composer(t, &host.composer, C_HOST, host.size, Placement::Docked);
    let parts = PickerParts {
        list: &host.list,
        size: host.size,
        width: host.width,
        inset: 0.0,
    };
    col()
        .key("root")
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .child(transcript(t, &host.transcript, T_HOST, host.size))
        .child(slot_view(t, &host.dock, host.size, D_HOST, docked))
        .children(picker(t, &host.picker, parts, P_HOST))
}

pub type View = fn(&DpHost, &mut Cx<DpHost>) -> El;

pub fn run_at(host: DpHost, size: (f32, f32)) -> Runtime<DpHost> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, dp_view as View, size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

pub fn settle(rt: &mut Runtime<DpHost>) {
    for _ in 0..240 {
        rt.frame(1.0 / 60.0);
    }
}

// Every brand in light and dark, at each size class.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool, (f32, f32))> {
    Embedded::ALL.into_iter().flat_map(|brand| {
        [false, true]
            .into_iter()
            .flat_map(move |dark| [PHONE, REGULAR, WIDE].map(|size| (brand, dark, size)))
    })
}

pub fn press(rt: &mut Runtime<DpHost>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

// A finger on the element keyed `key`, dragged down by `dy` in eight steps
// and let go.
pub fn drag_down(rt: &mut Runtime<DpHost>, key: &str, dy: f32) {
    let e = find(rt, key);
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    for i in 1..=8 {
        rt.pointer_move(x, y + dy * i as f32 / 8.0);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x, y + dy);
    rt.frame(1.0 / 60.0);
}

pub fn find(rt: &Runtime<DpHost>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub fn has(rt: &Runtime<DpHost>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

// The tree path of the focused element: a text field's focus sits on its
// inner input, under the key the view gave the field.
pub fn focus_path(rt: &Runtime<DpHost>) -> String {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .map(|e| e.path)
        .unwrap_or_default()
}

pub fn focused(rt: &Runtime<DpHost>) -> Option<String> {
    rt.presented_focus_key().map(str::to_owned)
}

pub fn assert_labelled(rt: &Runtime<DpHost>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} at {} has no label",
            e.key,
            e.path
        );
    }
}

// On a phone every pressable inside `within` meets the 44 pt target.
pub fn assert_touch(rt: &Runtime<DpHost>, within: &str) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting && e.role != "textbox" && e.path.contains(within))
    {
        if e.rect[2] < 0.5 || e.role == "region" || e.role == "listbox" {
            continue;
        }
        assert!(
            e.rect[3] >= 43.5,
            "{:?} at {} is {} tall",
            e.key,
            e.path,
            e.rect[3]
        );
    }
}

pub fn assert_still(rt: &Runtime<DpHost>) {
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.moving && e.loop_phase.is_none() && !e.path.contains("/sheen")
            // The ambient wash of the splash and the empty session drifts
            // by design (05-native-feel section 4).
            && !e.path.contains("ambient-wash")
        })
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}
