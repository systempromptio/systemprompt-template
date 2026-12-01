//! A Rune app on a `CAMetalLayer`: `mount` makes Rune's `LayerHost` for any
//! app state and view, and `Driver` is the one object-safe face the C ABI
//! drives, whatever the app's state type is.
//!
//! The GPU backend is chosen once per process before the first host
//! (`choose_backend`): Rune's native Metal backend, or wgpu's Metal backend.

use systemprompt_ui_components::theme::rune::embed::{EmbedFrame, LayerHost};
use systemprompt_ui_components::theme::rune::{
    self, AppSpec, GpuBackend, Runtime, TouchPhase, Waker,
};

use crate::a11y::{self, Act, Snapshot};
use crate::focus::{self, Field, Focus, Tracker};
use crate::keyboard::KeyboardMotion;
use crate::text;

/// Where and how to draw: the layer (a `CAMetalLayer *`), its size in points,
/// the screen scale, the appearance at launch and the waker Rune calls from
/// any thread when it wants a frame.
pub struct Config {
    pub layer: *mut std::ffi::c_void,
    pub viewport: (f32, f32),
    pub scale: f32,
    pub dark: bool,
    pub wake: Waker,
}

/// What the shell hands the runtime between frames.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Touch {
        id: u64,
        phase: TouchPhase,
        at: (f32, f32),
        time: f64,
    },
    Insert(String),
    DeleteBackward,
    Marked {
        text: String,
        selected: (usize, usize),
    },
    Unmark,
    Paste(String),
}

/// The system settings the shell follows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Setting {
    Dark(bool),
    ReducedMotion(bool),
    SafeArea([f32; 4]),
    KeyboardInset(f32),
    /// The duration and curve of the keyboard animation the next inset
    /// belongs to. Kept by the host (`Driver::keyboard_motion`) and passed to
    /// the phone state on its next poll: Rune has no setting for it at the pin.
    KeyboardMotion(KeyboardMotion),
}

pub trait Driver {
    fn frame(&mut self) -> (EmbedFrame, bool);
    fn resize(&mut self, viewport: (f32, f32), scale: f32);
    fn input(&mut self, input: Input);
    fn setting(&mut self, setting: Setting);
    /// The last keyboard animation the shell reported, if any.
    fn keyboard_motion(&self) -> Option<KeyboardMotion>;
    fn focus(&self) -> (&Focus, u32);
    fn field(&self) -> Option<Field>;
    fn accessibility(&mut self) -> (String, bool);
    fn accessibility_action(&mut self, index: usize, act: Act) -> bool;
    fn take_haptics(&mut self) -> Vec<u8>;
    fn take_urls(&mut self) -> Vec<String>;
}

struct Host<S: 'static> {
    layer: LayerHost<S>,
    focus: Tracker,
    a11y: Snapshot,
    keyboard_motion: Option<KeyboardMotion>,
}

impl<S: 'static> Host<S> {
    fn rt(&mut self) -> &mut Runtime<S> {
        self.layer.runtime_mut()
    }
}

impl<S: 'static> Driver for Host<S> {
    fn frame(&mut self) -> (EmbedFrame, bool) {
        let frame = self.layer.frame();
        let moved = self.focus.update(self.layer.runtime());
        (frame, moved)
    }

    fn resize(&mut self, viewport: (f32, f32), scale: f32) {
        self.layer.resize(viewport, scale);
    }

    fn input(&mut self, input: Input) {
        let secure = self.focus.current().secure;
        let rt = self.rt();
        match input {
            Input::Touch {
                id,
                phase,
                at,
                time,
            } => rt.touch(id, phase, at.0, at.1, time),
            Input::Insert(s) => text::insert(rt, &s, secure),
            Input::DeleteBackward => text::delete_backward(rt),
            Input::Marked { text, selected } => text::set_marked(rt, &text, selected),
            Input::Unmark => text::unmark(rt),
            Input::Paste(s) => text::paste(rt, &s),
        }
    }

    fn setting(&mut self, setting: Setting) {
        match setting {
            Setting::Dark(dark) => self.rt().set_system_dark(dark),
            Setting::ReducedMotion(on) => {
                self.rt().set_system_reduced_motion(on);
                crate::bridge::note_reduced_motion(on);
            },
            Setting::SafeArea(insets) => self.rt().set_safe_area(insets),
            Setting::KeyboardInset(points) => self.rt().set_keyboard_inset(points),
            Setting::KeyboardMotion(motion) => {
                self.keyboard_motion = Some(motion);
                crate::phone::note_keyboard_motion(motion);
            },
        }
    }

    fn keyboard_motion(&self) -> Option<KeyboardMotion> {
        self.keyboard_motion
    }

    fn focus(&self) -> (&Focus, u32) {
        (self.focus.current(), self.focus.generation())
    }

    fn field(&self) -> Option<Field> {
        focus::field(self.layer.runtime())
    }

    fn accessibility(&mut self) -> (String, bool) {
        let changed = self.a11y.refresh(self.layer.runtime());
        (self.a11y.json(), changed)
    }

    fn accessibility_action(&mut self, index: usize, act: Act) -> bool {
        let Some(item) = self.a11y.items().get(index).cloned() else {
            return false;
        };
        a11y::perform(self.layer.runtime_mut(), &item, act)
    }

    fn take_haptics(&mut self) -> Vec<u8> {
        let mut codes: Vec<u8> = self
            .layer
            .take_haptics()
            .into_iter()
            .map(crate::haptics::code)
            .collect();
        codes.extend(crate::phone::take_haptics());
        codes
    }

    fn take_urls(&mut self) -> Vec<String> {
        let mut urls = self.rt().take_url_requests();
        urls.extend(crate::phone::take_urls());
        urls
    }
}

/// Mounts `state` with `spec`'s view on `config`'s layer.
///
/// # Safety
/// `config.layer` must be a valid `CAMetalLayer` that outlives the returned
/// driver, and this must run on the main thread, as every driver call must.
pub unsafe fn mount<S: 'static>(
    config: Config,
    spec: &AppSpec<S>,
    state: S,
) -> Result<Box<dyn Driver>, String> {
    // SAFETY: the caller upholds `LayerHost::from_core_animation_layer`'s contract.
    let layer = unsafe {
        LayerHost::from_core_animation_layer(
            config.layer,
            spec,
            state,
            config.viewport,
            config.scale,
            config.dark,
            config.wake,
        )
    }?;
    let mut host = Host {
        layer,
        focus: Tracker::default(),
        a11y: Snapshot::default(),
        keyboard_motion: None,
    };
    host.focus.update(host.layer.runtime());
    Ok(Box::new(host))
}

/// Picks the GPU backend for every host from now on and starts compiling
/// Rune's pipeline on a thread, so the first frame does not wait for it.
pub fn choose_backend(metal: bool) {
    let backend = if metal {
        GpuBackend::Metal
    } else {
        GpuBackend::Wgpu
    };
    rune::prewarm_gpu_on(backend);
    rune::embed::prewarm();
}
