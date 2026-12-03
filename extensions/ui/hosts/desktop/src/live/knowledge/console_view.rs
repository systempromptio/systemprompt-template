//! The console and the download under way, drawn: the console in the
//! document's place while it is open, its entry for a manager above the
//! tree, and a streaming file's progress with its Cancel.

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, row};
use systemprompt_ui_views::components::typography;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::console::{KnowledgeConsoleHost, knowledge_console};

use super::super::LiveApp;
use super::console::{console_intent, console_page, open_console};
use super::stream::cancel_download;
use super::words::KnowledgeHostWords as W;

const fn name(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.knowledge.console.name
}

const CONSOLE: KnowledgeConsoleHost<LiveApp> = KnowledgeConsoleHost {
    send: console_intent,
    name,
};

#[must_use]
pub(super) fn console(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let page = console_page(&app.knowledge, app.locale);
    knowledge_console(t, (&page, &app.knowledge.console.name), CONSOLE, size)
}

#[must_use]
pub(super) fn console_entry(app: &LiveApp, t: &'static Tokens) -> Option<El> {
    (app.knowledge.console.manages && !app.knowledge.console.open).then(|| {
        ButtonProps::new("knowledge-console-open", W::Console.text(app.locale))
            .kind(ButtonKind::Ghost)
            .view(t, |s: &mut LiveApp| open_console(s))
    })
}

#[must_use]
pub(super) fn download_row(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    let desk = app.knowledge.download.as_ref()?;
    let said = desk.label(app.locale);
    Some(
        row()
            .key("knowledge-download")
            .role("status")
            .label(said.clone())
            .gap(t.layout.space.sm)
            .center_y()
            .child(typography::caption(t, size, said))
            .child(
                ButtonProps::new(
                    "knowledge-download-cancel",
                    W::CancelDownload.text(app.locale),
                )
                .kind(ButtonKind::Ghost)
                .view(t, |s: &mut LiveApp| cancel_download(s)),
            ),
    )
}
