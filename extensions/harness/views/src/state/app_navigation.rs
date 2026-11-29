//! Where the app is showing: the route, the sidebar, the session search and the
//! requests and links a launch hands over.

use crate::app::deeplink::{self, LaunchRequest, Link};
use crate::app::runtime;
use crate::composer::input::delivery;
use crate::state::app_state::{AppEvent, AppState};
use crate::state::rules::{LinkedSessionProject, linked_session_project};
use crate::strings::foundation as text;
use gpui_kit::Context;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::composer::{Submission, slash_command};
use systemprompt_harness::client::screen::frame::Route;
use systemprompt_harness_shared::Tone;
use systemprompt_harness_shared::contract::{ExtensionId, ScreenKey};

impl AppState {
    pub(crate) fn navigate(&mut self, route: Route<ScreenKey>, cx: &mut Context<Self>) {
        if self.route != route {
            self.route = route;
            cx.notify();
        }
    }

    pub(crate) fn toggle_screen(&mut self, key: ScreenKey, cx: &mut Context<Self>) {
        let route = Route::Screen(key);
        let next = if self.route == route {
            Route::Session
        } else {
            route
        };
        self.navigate(next, cx);
    }

    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        let open = self.sidebar_open;
        self.services
            .settings()
            .update(|settings| settings.sidebar_open = open);
        cx.notify();
    }

    pub(crate) fn set_search(&mut self, query: String, cx: &mut Context<Self>) {
        if self.search != query {
            self.search = query;
            cx.notify();
        }
    }

    pub fn handle_request(&mut self, request: &LaunchRequest, cx: &mut Context<Self>) {
        let scheme = self.services.identity().scheme();
        if let Some(directory) = request.project_directory(scheme) {
            self.open_project(directory, cx);
        }
        for link in &request.links {
            match deeplink::parse(scheme, link) {
                Ok(link) => self.apply_link(link, cx),
                Err(error) => {
                    tracing::warn!(error = %error, "link not understood");
                    Self::notify_user(Tone::Warning, text::LINK_NOT_UNDERSTOOD, cx);
                },
            }
        }
    }

    pub(super) fn apply_link(&mut self, link: Link, cx: &mut Context<Self>) {
        match link {
            Link::OpenProject { .. } => {},
            Link::NewSession { prompt, .. } => {
                self.new_session(cx);
                if let Some(prompt) = prompt {
                    cx.emit(AppEvent::Draft(prompt));
                }
            },
            Link::OpenSession { session } => self.open_linked_session(session, cx),
            Link::OpenSettings { page } => self.navigate(Route::Settings { page }, cx),
            Link::OpenScreen { extension, screen } => {
                self.open_linked_screen(&extension, screen.as_deref(), cx);
            },
            Link::OpenPicker { .. } => {
                self.navigate(Route::Session, cx);
                self.linked.record(&link);
                cx.notify();
            },
            Link::ConfirmRevert { ref session, .. } => {
                self.open_linked_session(session.clone(), cx);
                self.linked.record(&link);
                cx.notify();
            },
            Link::SignIn { .. } => {
                self.linked.record(&link);
                cx.notify();
            },
            Link::SubmitPrompt { text } => self.submit_linked_prompt(text, cx),
        }
    }

    // Why: a link names only the session, so its directory is read from the
    // store; once read, the session's own project is opened through the same
    // path a project link takes, unless the user has moved on meanwhile.
    fn open_linked_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.select_session(id.clone(), cx);
        let engine = self.services.engine().clone();
        let lookup = id.clone();
        let job = async move {
            let session = engine.get(&lookup).await?;
            Ok::<_, systemprompt_engine::run::EngineError>(session.map(|session| {
                let exists = session.directory.is_dir();
                (session.directory, exists)
            }))
        };
        let task = runtime::spawn(cx, self.services.runtime(), job, move |this, result, cx| {
            let (directory, exists) = match result {
                Ok(Some(found)) => found,
                Ok(None) => {
                    tracing::warn!(session = %id, "linked session not in the store");
                    return;
                },
                Err(error) => {
                    tracing::warn!(session = %id, error = %error, "linked session not read");
                    return;
                },
            };
            if this.current.as_ref() != Some(&id) {
                return;
            }
            let open = this
                .project
                .as_ref()
                .map(|project| project.directory.as_path());
            match linked_session_project(open, &directory, exists) {
                LinkedSessionProject::Stay => {
                    if !exists {
                        tracing::info!(directory = %directory.display(), "linked session's directory is gone");
                    }
                },
                LinkedSessionProject::Switch(directory) => {
                    this.open_project(directory, cx);
                    this.select_session(id, cx);
                },
            }
        });
        self.keep(task);
    }

    fn open_linked_screen(
        &mut self,
        extension: &ExtensionId,
        screen: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = self.contributions.linked(extension, screen) else {
            tracing::warn!(extension = %extension, screen = ?screen, "linked screen not on offer");
            Self::notify_user(Tone::Warning, text::LINK_NOT_UNDERSTOOD, cx);
            return;
        };
        self.navigate(Route::Screen(key), cx);
    }

    // Why: the link comes from outside the app. It is sent only where the
    // composer would send it and only on a channel that sends linked prompts;
    // otherwise it waits in the composer for the user.
    fn submit_linked_prompt(&mut self, prompt: String, cx: &mut Context<Self>) {
        self.navigate(Route::Session, cx);
        let identity = self.services.identity();
        let sends = deeplink::submits_prompts(identity.channel())
            && !self.needs_sign_in()
            && !self.models.is_empty()
            && slash_command(&prompt, &self.commands).is_none();
        if !sends {
            tracing::info!("a linked prompt is left as a draft");
            cx.emit(AppEvent::Draft(prompt));
            return;
        }
        let preference = self
            .services
            .settings()
            .read(|settings| settings.composer.delivery);
        let submission = Submission::text(prompt.trim_end(), delivery(preference, false));
        self.send(submission, cx);
    }
}
