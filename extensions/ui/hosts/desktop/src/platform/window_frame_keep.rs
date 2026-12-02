//! Restoring and keeping the window's frame through Rune's placement hooks.
//! The launch reopens at the frame of the arrangement seen last; once the
//! native window exists the displays are read, and the frame of the
//! arrangement connected now (or the guard's centred one) replaces it when
//! they differ. Each move, resize or state change is written after the
//! window has been still for a moment, and once more as the app quits.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use systemprompt_ui_views::components::theme::rune::{
    self, App, AppHandle, Tx, WindowHandle, WindowPlacement,
};

use super::{Frames, Placement, Saved, Screen, arrangement, guard, screens};

// Why: a drag reports many placements; the file is written once it stops.
const SETTLE: Duration = Duration::from_millis(500);
// Why: the size a window opens at with nothing saved (the live app's own).
const FIRST_SIZE: (f32, f32) = crate::live::prefs::FIRST_SIZE;

struct Kept {
    frames: Frames,
    // Why: bumped by every change, so the writer knows a drag went on.
    changes: u64,
    written: u64,
    // Why: the display the window was last on and its arrangement, so the
    // display list is read again only when the window changes display.
    display: Option<((i32, i32), (u32, u32))>,
    key: String,
}

struct Memory {
    file: PathBuf,
    kept: Mutex<Kept>,
    changed: Condvar,
}

static MEMORY: OnceLock<Memory> = OnceLock::new();

fn memory() -> Option<&'static Memory> {
    MEMORY.get()
}

fn write(memory: &Memory, kept: &mut Kept) {
    if kept.written == kept.changes {
        return;
    }
    kept.written = kept.changes;
    if let Err(error) = kept.frames.save(&memory.file) {
        tracing::warn!(%error, "the window's frame could not be kept");
    }
}

#[expect(
    clippy::significant_drop_tightening,
    reason = "a Condvar wait takes the guard back each round, so it is held across the loop"
)]
fn writer(memory: &'static Memory) {
    let mut kept = memory.kept.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        while kept.written == kept.changes {
            kept = memory
                .changed
                .wait(kept)
                .unwrap_or_else(PoisonError::into_inner);
        }
        let mut seen = kept.changes;
        loop {
            kept = memory
                .changed
                .wait_timeout(kept, SETTLE)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
            if kept.changes == seen {
                break;
            }
            seen = kept.changes;
        }
        write(memory, &mut kept);
    }
}

fn arrangement_now() -> (Vec<Screen>, String) {
    let screens = screens(&rune::displays());
    let key = arrangement(&screens);
    (screens, key)
}

#[expect(
    clippy::significant_drop_tightening,
    reason = "the record and its notify happen under one guard, so the writer never sees half a change"
)]
fn placed<S>(_: &mut S, placement: WindowPlacement, _: &mut Tx) -> bool {
    let (Some(memory), Some(seen)) = (memory(), Saved::from_placement(&placement)) else {
        return false;
    };
    let mut kept = memory.kept.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.display != placement.display || kept.key.is_empty() {
        kept.display = placement.display;
        kept.key = arrangement_now().1;
    }
    let key = kept.key.clone();
    if kept.frames.record(&key, seen, placement.restore.is_some()) {
        kept.changes += 1;
        memory.changed.notify_one();
    }
    false
}

fn flush() {
    if let Some(memory) = memory() {
        let mut kept = memory.kept.lock().unwrap_or_else(PoisonError::into_inner);
        write(memory, &mut kept);
    }
}

// Why: Rune takes a logical size and, outside macOS, a position in desktop
// pixels, where the frame keeps desktop pixels.
fn move_to<S: 'static>(window: &WindowHandle, app: &AppHandle<S>, saved: Saved, scale: f64) {
    let unit = if super::POINTS {
        1.0
    } else {
        super::unit(scale, false)
    };
    let f = saved.frame;
    let state = (saved.maximised, saved.full_screen);
    app.update(move |_, tx| {
        tx.set_full_screen(false);
        if tx.window_maximized() {
            tx.toggle_maximized();
        }
    });
    window.resize_instant(((f.w / unit) as f32, (f.h / unit) as f32));
    if super::POINTS {
        window.set_logical_position((f.x, f.y));
    } else {
        window.set_position((f.x.round() as i32, f.y.round() as i32));
    }
    if state != (false, false) {
        app.update(move |_, tx| {
            if state.0 != tx.window_maximized() {
                tx.toggle_maximized();
            }
            tx.set_full_screen(state.1);
        });
    }
}

// Why: once, at the first native window: a window Rune makes again (the
// Dock's reopen, a GPU release) keeps the frame it had.
fn check<S: 'static>(window: &WindowHandle, app: &AppHandle<S>, opened: Option<Saved>) {
    let Some(memory) = memory() else { return };
    let (screens, key) = arrangement_now();
    let wanted = {
        let mut kept = memory.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.key.clone_from(&key);
        kept.frames.by_arrangement.get(&key).copied().or(opened)
    };
    let Some(wanted) = wanted else { return };
    let scale = screens.iter().find(|s| s.primary).map_or(1.0, |s| s.scale);
    match guard(wanted.frame, &screens, FIRST_SIZE) {
        Some(Placement::AsSaved) if Some(wanted) != opened => {
            move_to(window, app, wanted, wanted.scale);
        },
        Some(Placement::Centred(frame)) => {
            let centred = Saved {
                frame,
                scale,
                maximised: false,
                full_screen: false,
            };
            move_to(window, app, centred, scale);
        },
        Some(Placement::AsSaved) | None => {},
    }
}

// Why: the frames sit under the data root the rest of the window's state
// uses, so a copy on its own root (`--data-root`, the driven walk) keeps
// its own and never moves the installed app's window.
pub fn remember<S: 'static>(app: App<S>, root: &std::path::Path) -> App<S> {
    let file = Frames::file(root);
    let frames = Frames::load(&file);
    let opened = frames.last_saved();
    let kept = Kept {
        frames,
        changes: 0,
        written: 0,
        display: None,
        key: String::new(),
    };
    let memory = MEMORY.get_or_init(|| Memory {
        file,
        kept: Mutex::new(kept),
        changed: Condvar::new(),
    });
    let spawned = std::thread::Builder::new()
        .name("harness-window-frame".to_owned())
        .spawn(move || writer(memory));
    if let Err(error) = spawned {
        tracing::warn!(%error, "the window's frame is kept only when the app quits");
    }
    let handle = app.handle();
    let mut first = true;
    let app = app
        .on_placement(placed::<S>)
        .on_display_close(flush)
        .on_window(move |window| {
            if std::mem::take(&mut first) {
                check(window, &handle, opened);
            }
        });
    match opened {
        Some(saved) => app.window_placement(saved.placement()),
        None => app,
    }
}
