//! A start that fails explains itself. A failure before Rune's event loop
//! runs (the arguments, the app's data, the test driver) opens a small
//! window: the cause in one sentence, where the log is, Open log folder and
//! Quit. A failure of the event loop or of the window itself cannot draw a
//! Rune window, since an event loop is made once per process, so the cause
//! goes to the log on every system and to the system's message box on
//! Windows, where a windowed program has no console.

use std::path::PathBuf;
use std::sync::OnceLock;

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El, Tx, col, row};
use systemprompt_ui_views::components::theme::{UiTheme, current};
use systemprompt_ui_views::components::{surface, typography};

use systemprompt_ui_desktop::live::drive::DriveError;
use systemprompt_ui_desktop::live::launch::LaunchError;
use systemprompt_ui_desktop::live::prefs::Prefs;
use systemprompt_ui_desktop::live::toasts::words::HostWords as W;
use systemprompt_ui_desktop::platform::{self, WindowError};

use crate::cli::CliError;

// Why: flags that make a run headless, so its failure is read on standard
// error, not in a window.
pub(crate) const HEADLESS: [&str; 3] = ["--snap", "--tree", "--script"];

const SIZE: (f32, f32) = (460.0, 220.0);

#[derive(Debug, thiserror::Error)]
pub(crate) enum StartFailure {
    #[error("the launch arguments were not understood ({0})")]
    Arguments(#[source] CliError),
    #[error("its data could not be opened ({0})")]
    Data(#[source] LaunchError),
    #[error("the test driver could not start ({0})")]
    Driver(#[source] DriveError),
    #[error("the window could not be opened ({0})")]
    Window(#[source] WindowError),
}

impl StartFailure {
    // Why: the event loop is made once per process; after it failed no
    // Rune window can be drawn.
    #[must_use]
    pub(crate) const fn drawable(&self) -> bool {
        !matches!(self, Self::Window(_))
    }

    fn cause(&self, locale: Locale) -> String {
        let (words, detail) = match self {
            Self::Arguments(error) => (W::FailureArguments, error.to_string()),
            Self::Data(error) => (W::FailureData, error.to_string()),
            Self::Driver(error) => (W::FailureDriver, error.to_string()),
            Self::Window(error) => (W::FailureWindow, error.to_string()),
        };
        words.say(locale, &[("detail", &detail)])
    }

    #[must_use]
    pub(crate) fn sentence(&self, product: &str, locale: Locale) -> String {
        let cause = self.cause(locale);
        W::FailureCause.say(locale, &[("app", product), ("cause", &cause)])
    }
}

#[must_use]
pub(crate) fn log_line(folder: Option<&PathBuf>, locale: Locale) -> String {
    folder.map_or_else(
        || W::FailureNoLog.text(locale).to_owned(),
        |dir| W::FailureLogAt.say(locale, &[("folder", &dir.display().to_string())]),
    )
}

#[derive(Debug, Clone, Default)]
struct Shown {
    sentence: String,
    log: Option<PathBuf>,
    locale: Locale,
    quit: bool,
}

static SHOWN: OnceLock<Shown> = OnceLock::new();

fn init() -> Shown {
    SHOWN.get().cloned().unwrap_or_default()
}

fn poll(shown: &mut Shown, _: f64, tx: &mut Tx) -> bool {
    if shown.quit {
        tx.quit();
    }
    false
}

fn open_log(shown: &mut Shown) {
    if let Some(dir) = &shown.log
        && let Err(error) = open::that_detached(dir)
    {
        tracing::warn!(%error, dir = %dir.display(), "the log folder could not be opened");
    }
}

fn view(shown: &Shown, cx: &mut Cx<Shown>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = SizeClass::Regular;
    let s = &t.layout.space;
    let mut actions = row().key("start-failure-actions").gap(s.sm).center_y();
    if shown.log.is_some() {
        actions = actions.child(
            ButtonProps::new("open-log", W::FailureOpenLog.text(shown.locale))
                .kind(ButtonKind::Secondary)
                .view(t, open_log),
        );
    }
    actions = actions.child(
        ButtonProps::new("quit", W::FailureQuit.text(shown.locale))
            .kind(ButtonKind::Primary)
            .view(t, |shown: &mut Shown| shown.quit = true),
    );
    let body = col()
        .key("start-failure")
        .role("alert")
        .w_full()
        .h_full()
        .padding(s.lg)
        .gap(s.md)
        .child(typography::body(t, size, shown.sentence.clone()).key("start-failure-cause"))
        .child(
            typography::meta(t, size, log_line(shown.log.as_ref(), shown.locale))
                .key("start-failure-log"),
        )
        .child(actions);
    surface::content(t, body)
}

// Why: every failure is written to the log; a drawable one opens the
// window, and one that is not, or a window that cannot open, falls back to
// the system's message box on Windows and to standard error elsewhere.
pub(crate) fn explain(
    theme: &'static UiTheme,
    failure: &StartFailure,
    own_root: Option<&std::path::Path>,
) {
    let identity = systemprompt_harness_brand::identity();
    // Why: a start that fails may not have read the person's settings, so
    // it speaks the system's language.
    let locale = Prefs::default().locale();
    let sentence = failure.sentence(identity.display_name(), locale);
    let log = platform::log_folder(identity, own_root);
    tracing::error!(%failure, "the app could not start");
    let shown = if failure.drawable() {
        Shown {
            sentence: sentence.clone(),
            log: log.clone(),
            locale,
            quit: false,
        }
    } else {
        return native(identity.display_name(), &sentence, (log.as_ref(), locale));
    };
    if SHOWN.set(shown).is_err() {
        return native(identity.display_name(), &sentence, (log.as_ref(), locale));
    }
    let spec = AppSpec::new(identity.display_name(), SIZE, init, view);
    let ran = App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        poll: Some(poll),
        ..spec
    })
    .args(Vec::new())
    .try_run();
    if let Err(error) = ran {
        tracing::error!(%error, "the failure window could not open either");
        native(identity.display_name(), &sentence, (log.as_ref(), locale));
    }
}

// Why: a window launch that fails says so where the person looks, then
// ends the process as a failed start.
#[expect(
    clippy::exit,
    reason = "a failed start ends the process with its own code"
)]
pub(crate) fn explained(failure: &StartFailure, own_root: Option<&std::path::Path>) -> ! {
    explain(current(), failure, own_root);
    std::process::exit(2)
}

#[expect(
    clippy::print_stderr,
    reason = "a start failure reaches a person at a terminal before any log exists"
)]
fn native(product: &str, sentence: &str, (log, locale): (Option<&PathBuf>, Locale)) {
    let text = format!("{sentence}\n{}", log_line(log, locale));
    eprintln!("{text}");
    platform::native_failure(product, &text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_failure_reads_as_one_sentence_and_only_the_window_is_undrawable() {
        let data = StartFailure::Data(LaunchError::Twice);
        assert_eq!(
            data.sentence("Harness", Locale::En),
            "Harness could not start: its data could not be opened (the live app was opened twice)."
        );
        assert!(data.drawable());
        assert!(StartFailure::Arguments(CliError::Needs("--brand".to_owned())).drawable());
        assert!(!StartFailure::Window(WindowError::Rune("no display".to_owned())).drawable());
        assert!(log_line(Some(&PathBuf::from("/logs")), Locale::En).contains("/logs"));
        assert!(log_line(None, Locale::En).starts_with("No log file"));
        assert_eq!(
            data.sentence("Harness", Locale::Nl),
            "Harness kon niet starten: de gegevens konden niet worden geopend (the live app was opened twice)."
        );
    }
}
