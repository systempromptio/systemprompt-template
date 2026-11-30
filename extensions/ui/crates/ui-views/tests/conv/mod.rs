// Shared by the transcript and composer tests: a host holding the session
// state both views read, a fixture conversation built from core's models,
// and the checks every state runs.

pub mod fixture;

use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Env, Runtime, col};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerState, Insets, Placement, composer, empty_session,
};
use systemprompt_ui_views::transcript::{
    TranscriptHost, TranscriptIntent, TranscriptState, transcript,
};

pub use systemprompt_ui_views::components::theme::rune::motion_gate::Run;

pub const BRAND: Embedded = Embedded::Systemprompt;
pub const PHONE: (f32, f32) = (390.0, 844.0);
pub const DESKTOP: (f32, f32) = (1024.0, 768.0);
pub const WIDE: (f32, f32) = (1600.0, 960.0);

pub struct SessionHost {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub empty: bool,
    pub insets: Insets,
    pub suggestions: Vec<String>,
    pub t_intents: Vec<TranscriptIntent>,
    pub c_intents: Vec<ComposerIntent>,
}

impl SessionHost {
    pub fn new(brand: Embedded, dark: bool) -> Self {
        Self {
            brand,
            dark,
            size: SizeClass::Regular,
            transcript: fixture::ready(),
            composer: ComposerState {
                model: Some("claude-sonnet".to_owned()),
                ..ComposerState::default()
            },
            empty: false,
            insets: Insets::default(),
            suggestions: vec![
                "Review the open pull request".to_owned(),
                "Explain this project".to_owned(),
                "Fix the failing test".to_owned(),
            ],
            t_intents: Vec::new(),
            c_intents: Vec::new(),
        }
    }

    pub fn sized(brand: Embedded, dark: bool, size: (f32, f32)) -> Self {
        let mut host = Self::new(brand, dark);
        host.size = SizeClass::from_width(size.0);
        host
    }

    pub fn tokens(&self) -> &'static Tokens {
        UiTheme::embedded(self.brand).tokens(self.dark)
    }
}

pub fn apply_t(host: &mut SessionHost, intent: TranscriptIntent) {
    host.transcript.apply(&intent);
    host.t_intents.push(intent);
}

// The host's side of a send: the session takes it and the composer moves to
// the dock.
pub fn apply_c(host: &mut SessionHost, intent: ComposerIntent) {
    if intent == ComposerIntent::Send && host.composer.can_send() {
        host.empty = false;
        host.composer.accepted();
    }
    host.c_intents.push(intent);
}

pub fn read(host: &SessionHost) -> &TranscriptState {
    &host.transcript
}

pub fn write(host: &mut SessionHost) -> &mut TranscriptState {
    &mut host.transcript
}

pub fn draft(host: &mut SessionHost) -> &mut ComposerState {
    &mut host.composer
}

pub const T_HOST: TranscriptHost<SessionHost> = TranscriptHost {
    read,
    write,
    send: apply_t,
};

pub const C_HOST: ComposerHost<SessionHost> = ComposerHost {
    state: draft,
    send: apply_c,
};

pub fn session_view(host: &SessionHost, _: &mut Cx<SessionHost>) -> El {
    let t = host.tokens();
    let root = col().key("root").w_full().h_full().fill(t.kit.c.page);
    if host.empty {
        let centred = composer(t, &host.composer, C_HOST, host.size, Placement::Centred);
        return root.child(empty_session(
            t,
            &host.suggestions,
            centred,
            host.size,
            apply_c,
        ));
    }
    root.child(transcript(t, &host.transcript, T_HOST, host.size))
        .child(composer(
            t,
            &host.composer,
            C_HOST,
            host.size,
            Placement::Docked(host.insets),
        ))
}

pub type View = fn(&SessionHost, &mut Cx<SessionHost>) -> El;

pub fn run_at(host: SessionHost, size: (f32, f32)) -> Runtime<SessionHost> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, session_view as View, size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

// Every brand in light and dark, at each size class.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool, (f32, f32))> {
    Embedded::ALL.into_iter().flat_map(|brand| {
        [false, true]
            .into_iter()
            .flat_map(move |dark| [PHONE, DESKTOP, WIDE].map(|size| (brand, dark, size)))
    })
}

pub fn find(rt: &Runtime<SessionHost>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub fn at(rt: &Runtime<SessionHost>, suffix: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.path.ends_with(suffix) && !e.exiting)
        .unwrap_or_else(|| panic!("no element at {suffix}"))
}

pub fn has(rt: &Runtime<SessionHost>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

pub fn assert_labelled(rt: &Runtime<SessionHost>) {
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

// On a phone every pressable meets the minimum hit target.
pub fn assert_targets(rt: &Runtime<SessionHost>, t: &Tokens) {
    let min = t.layout.min_hit_target - 0.5;
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting && e.role != "textbox")
    {
        if e.rect[2] < 0.5 {
            continue;
        }
        assert!(
            e.rect[3] >= min,
            "{:?} at {} is {} tall, under the hit target",
            e.key,
            e.path,
            e.rect[3]
        );
    }
}

pub fn assert_still(rt: &Runtime<SessionHost>) {
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        // Why: a skeleton's sheen is its loop, meant to move from the start.
        .filter(|e| e.moving && e.loop_phase.is_none() && !e.path.contains("/sheen"))
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}
