//! The live window, composed only of the theming session's views: the
//! sign-in gate over the frame until an account is signed in, then the
//! title bar, the sidebar of the project's sessions, the open session's
//! header, transcript and composer with the approval dock above it (or the
//! empty session with the composer centred), and the model picker over all
//! of it. The host builds their models; it draws nothing of its own.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use systemprompt_harness::client::screen::frame::{FrameModel, Route, TitleBarModel};
use systemprompt_harness::client::screen::governance::{Inputs, InstanceName, SyncLine, instances};
use systemprompt_harness::client::screen::sidebar::{SidebarInput, SidebarModel, sidebar_model};
use systemprompt_ui_views::components::theme::{Tokens, current};
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::components::theme::rune_kit::TextInput;
use systemprompt_ui_views::composer::{Placement, composer, empty_session};
use systemprompt_ui_views::docks::{dock, with_composer};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameParts, HeaderParts, SidebarParts, SizeClass, TitleBarStatus, frame,
    session_header, sidebar, titlebar,
};
use systemprompt_ui_views::pickers::{PickerList, PickerParts, model_items, picker};
use systemprompt_ui_views::signin::{Insets, SignInModel, sign_in};
use systemprompt_ui_views::transcript::transcript;

use super::intents::{self, C_HOST, D_HOST, P_HOST, T_HOST};
use super::{LiveApp, gate};

const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

fn day_of(today: NaiveDate) -> impl Fn(i64) -> NaiveDate {
    move |ms| {
        Local
            .timestamp_millis_opt(ms)
            .single()
            .map_or(today, |at| at.date_naive())
    }
}

impl LiveApp {
    #[must_use]
    pub fn needs_sign_in(&self) -> bool {
        self.accounts.needs_sign_in()
    }

    #[must_use]
    pub fn sidebar_rows(&self) -> SidebarModel {
        let today = Local::now().date_naive();
        sidebar_model(
            SidebarInput {
                list: &self.sessions,
                query: &self.search.text,
                loading: self.listing,
                today,
                expanded: &self.expanded,
                current: self.current(),
                statuses: &self.statuses,
            },
            day_of(today),
        )
    }

    // Why: the active instance's name and sync line, as core's governance
    // model words them.
    #[must_use]
    pub fn instance(&self) -> (Option<InstanceName>, SyncLine) {
        let rows = instances(Inputs {
            accounts: &self.accounts,
            sync: self.sync.as_ref(),
            last_synced: None,
            now: Utc::now(),
        });
        rows.into_iter()
            .find(|row| row.active)
            .map_or((None, SyncLine::SignedOut), |row| (Some(row.name), row.sync))
    }

    #[must_use]
    pub fn model_list(&self) -> PickerList {
        if !self.models_loaded {
            return PickerList::Loading;
        }
        PickerList::Ready(model_items(
            &self.models,
            self.model.as_deref(),
            &self.recent_models,
        ))
    }
}

fn reading(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> (El, Option<El>) {
    let mut chips = app.composer.clone();
    chips.model = app.model_name().map(str::to_owned);
    if app.open.is_some() {
        let docked = composer(t, &chips, C_HOST, size, Placement::Docked);
        let stacked = with_composer(t, dock(t, &app.dock, size, D_HOST, false), docked);
        return (transcript(t, &app.transcript, T_HOST, size), Some(stacked));
    }
    let centred = composer(t, &chips, C_HOST, size, Placement::Centred);
    (empty_session(t, &[], centred, size, intents::composer), None)
}

pub fn view(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    let t = current().tokens(cx.system_dark());
    let width = cx
        .layout_with("frame", |r| r[2])
        .unwrap_or(app.window.frame.width);
    let size = SizeClass::from_width(width);
    let open = if size.is_compact() {
        app.drawer.is_open()
    } else {
        app.sidebar_open()
    };
    let window_controls = if size.is_compact() {
        0.0
    } else {
        cx.titlebar_inset()
    };
    let (instance, sync) = app.instance();
    let status = TitleBarStatus {
        instance: instance.as_ref(),
        sync,
        window_controls,
        inspector: None,
    };
    let needs = app.needs_sign_in();
    let name = app
        .project
        .file_name()
        .map_or_else(|| app.project.display().to_string(), |n| n.to_string_lossy().into_owned());
    let bar = TitleBarModel::new(open, Some((name.as_str(), app.project.as_path())), 1, needs);
    let search = TextInput::new(&app.search)
        .label(SEARCH)
        .placeholder(SEARCH_HINT)
        .width(None)
        .on_edit(|s: &mut LiveApp| &mut s.search)
        .build(&t.kit)
        .key("search-field");
    let side = SidebarParts {
        destinations: &[],
        search: Some(search),
        filter: None,
        status,
        signed_in: !needs,
        open,
    };
    let model = FrameModel::<()>::new(needs, app.gate.is_some(), open, &Route::Session, app.current());
    let (main, docked) = reading(app, t, size);
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, size, intents::frame),
        sidebar(t, &app.sidebar_rows(), side, size, intents::frame),
        main,
    );
    let header = app.open.as_ref().map(|o| (o.id.clone(), o.header()));
    if let Some((id, state)) = &header {
        let head = HeaderParts {
            state,
            session: id,
            model: app.model_name(),
        };
        parts.header = Some(session_header(t, &head, size, intents::frame));
    }
    let safe = cx.safe_area();
    let known = gate::known(&app.accounts);
    if let Some(g) = &app.gate {
        let signin = SignInModel {
            stage: g.stage.clone(),
            address: &app.address,
            known: &known,
            insets: Insets {
                keyboard: cx.keyboard_inset(),
                safe_bottom: safe[2],
            },
            reduced_motion: cx.is_reduced_motion(),
        };
        parts.gate = Some(sign_in(t, &signin, |s: &mut LiveApp| &mut s.address, size, gate::apply));
    }
    parts.composer = docked;
    parts.drawer = app.drawer;
    parts.inspector_drawer = app.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = safe;
    parts.width = width;
    let events = FrameEvents {
        send: intents::frame,
        drawer: |s: &mut LiveApp| &mut s.drawer,
        inspector: |s: &mut LiveApp| &mut s.inspector_drawer,
    };
    let list = app.model_list();
    let pick = PickerParts {
        list: &list,
        size,
        width,
        inset: safe[2].max(cx.keyboard_inset()),
    };
    col()
        .key("window")
        .w_full()
        .h_full()
        .child(frame(t, &model, size, parts, events))
        .children(picker(t, &app.picker, pick, P_HOST))
}
