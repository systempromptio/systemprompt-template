//! The live window, composed only of the theming session's views:
//!
//! the sign-in gate over the frame until an account is signed in, then the
//! shell (`shell`: the sidebar, the conversation and the working pane as three
//! columns at Regular and Wide, the drawer and the pushed pane at Compact), and
//! the model picker, the palette and the dialogs over all of it.
//!
//! The host builds their models; it draws nothing of its own.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use systemprompt_harness::client::screen::frame::{FrameModel, Route};
use systemprompt_harness::client::screen::governance::{
    Inputs, InstanceModel, SyncLine, instances,
};
use systemprompt_harness::client::screen::sidebar::{SidebarInput, SidebarModel, sidebar_model};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::motion::still_root;
use systemprompt_ui_views::components::text_field::TextFieldProps;
use systemprompt_ui_views::components::theme::rune::{Cx, El, KeyEvent, TextEdit, col};
use systemprompt_ui_views::components::theme::{Tokens, UiTheme, current};
use systemprompt_ui_views::frame::work::ColumnDrag;
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameParts, SizeClass, TitleBarStatus, frame, title_bar_height,
};
use systemprompt_ui_views::pickers::{PickerKind, PickerList, PickerParts, model_items, picker};
use systemprompt_ui_views::signin::{Insets, SignInModel, sign_in};
use systemprompt_ui_views::transcript::{Reading, set_reading};

use super::intents::{self, P_HOST};
use super::shell::{self, Shell};
use super::{LiveApp, destinations, drive, gate, palette, projects, work};

// Why: the height of the bar the view draws as the window's own, which
// `main` hands the platform layer, so the system draws its caption buttons
// over that one row and no caption of its own above it (NF-23).
#[must_use]
#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
pub fn title_bar(theme: &'static UiTheme) -> Option<f32> {
    Some(title_bar_height(theme.tokens(false)))
}

const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

// Why: the views take plain lenses; named functions tie each borrow to the
// state it comes from.
const fn address(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.address
}

const fn search_field(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.search
}

const fn drawer(s: &mut LiveApp) -> &mut DrawerState {
    &mut s.drawer
}

const fn columns(s: &mut LiveApp) -> &mut ColumnDrag {
    &mut s.work.columns
}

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

    // Why: the active instance as core's governance model words it: its
    // name and its sync line, for the sidebar's foot (NF-27).
    #[must_use]
    pub fn active_instance(&self) -> Option<InstanceModel> {
        instances(Inputs {
            accounts: &self.accounts,
            sync: self.sync.as_ref(),
            last_synced: None,
            now: Utc::now(),
        })
        .into_iter()
        .find(|row| row.active)
        .map(|mut row| {
            row.sync = self.unanswered(row.sync);
            row
        })
    }

    #[must_use]
    pub fn sync_line(&self) -> SyncLine {
        self.active_instance()
            .map_or(SyncLine::SignedOut, |row| row.sync)
    }

    // Why: the destinations the instance states it does not admit, drawn
    // disabled with their reason (N11, N13), and Settings for a signed-in
    // person (NF-27).
    #[must_use]
    pub fn destinations(&self) -> Vec<Destination> {
        let mut listed = destinations::sidebar(&self.admissions.model());
        listed.extend(destinations::drive::entry(self));
        listed.extend(destinations::brain::entry(self));
        listed.extend(destinations::governance::entry(self));
        listed.extend(destinations::notifications::entry(self));
        if !self.needs_sign_in() {
            listed.push(self.settings_row());
        }
        listed
    }

    // Why: the list the open picker shows: the recent folders for the
    // project switcher, else the models.
    #[must_use]
    pub fn picker_list(&self) -> PickerList {
        match self.picker.kind() {
            Some(PickerKind::Project) => self.project_list(),
            Some(PickerKind::Session) => self.session_list(),
            _ => self.suggestion_list().unwrap_or_else(|| self.model_list()),
        }
    }

    #[must_use]
    pub fn model_list(&self) -> PickerList {
        if !self.models_loaded {
            return PickerList::Loading;
        }
        if let Some(cause) = self.unanswered_cause().filter(|_| self.models.is_empty()) {
            return PickerList::Failed { cause };
        }
        PickerList::Ready(model_items(
            &self.models,
            self.model.as_deref(),
            &self.recent_models,
        ))
    }
}

fn search(app: &LiveApp, t: &'static Tokens) -> El {
    TextFieldProps::new("search-shell", SEARCH)
        .labelless()
        .placeholder(SEARCH_HINT)
        .leading_icon(t.kit.glyph.search)
        .input_key("search-field")
        .view(t, &app.search, search_field)
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub fn view(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    super::motion::environment(app, cx);
    set_reading(Reading::from(app.layout()));
    crate::platform::show_tray(app.tray_status());
    let t = current().tokens(app.dark(cx.system_dark()));
    let width = cx
        .layout_with("frame", |r| r[2])
        .unwrap_or(app.window.frame.width);
    let size = SizeClass::from_width(width);
    // Why: what the system's own window buttons take at each end of the
    // bar; a compact window stands for a phone, which has none.
    let chrome = cx.chrome_insets();
    let (window_controls, caption_trailing) = if size.is_compact() {
        (0.0, 0.0)
    } else {
        (chrome.leading, chrome.trailing)
    };
    let active = app.active_instance();
    // Why: only what this window wires is offered: the instance and its
    // sync line with its fix, the project switcher over the recent folders,
    // the command palette and the working pane's toggle; elsewhere it is
    // left out, with its chord and palette entry (N13).
    let status = TitleBarStatus {
        instance: active.as_ref().map(|row| &row.name),
        sync: Some(active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync)),
        status_open: false,
        switcher: Some(app.picker.kind() == Some(PickerKind::Project)),
        palette: Some(app.palette.is_open()),
        window_controls,
        pane: Some(app.work.side.open),
        key_review: app.key_awaits_review(),
    };
    let needs = app.needs_sign_in();
    let name = app.project.as_deref().map(projects::folder_name);
    let listed = app.destinations();
    let inputs = Shell {
        status,
        project: name.as_deref(),
        search: search(app, t),
        destinations: &listed,
        signed_in: !needs,
        reduced_motion: cx.is_reduced_motion(),
        width,
        caption_trailing,
    };
    let mut layer = Vec::new();
    let parts = shell::parts(app, t, size, inputs, &mut layer);
    let open = if size.is_compact() {
        app.drawer.is_open()
    } else {
        app.work.sidebar.open
    };
    let model = FrameModel::<()>::new(
        needs,
        app.gate.is_some(),
        open,
        &Route::Session,
        app.current(),
    );
    let mut parts = finish(app, cx, t, size, parts, [width, caption_trailing]);
    parts.offers = status.offers();
    parts.layout = app.frame_layout();
    let entries = palette::entries(app, parts.offers, &listed);
    palette::layer(app, t, &entries, &mut layer);
    super::session_menu::delete_confirmation(app, t, &mut layer);
    super::edits::view::dialogs(app, t, &mut layer);
    super::update::view::layer(app, t, &mut layer);
    layer.extend(super::toasts::region(app, t));
    let events = FrameEvents {
        send: intents::frame,
        drawer,
        work: work::work,
        columns,
    };
    drive::observe(app, cx);
    let list = app.picker_list();
    let safe = cx.safe_area();
    let pick = PickerParts {
        list: &list,
        size,
        width,
        inset: safe[2].max(cx.keyboard_inset()),
    };
    still_root(super::attachments::drop_zone(col()))
        .key("window")
        .w_full()
        .h_full()
        .on_key(|app: &mut LiveApp, ev: &KeyEvent, _| {
            super::menubar::key(app, ev) || destinations::page_key(app, ev)
        })
        .child(frame(t, &model, size, parts, events))
        .children(picker(t, &app.picker, pick, P_HOST))
        .children(layer)
}

// Why: what every shell shares: the sign-in gate over it, the drawers' states,
// motion, the safe area and the caption. `edges` is the window's width and what
// its own buttons take at the trailing edge.
#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
fn finish(
    app: &LiveApp,
    cx: &Cx<LiveApp>,
    t: &'static Tokens,
    size: SizeClass,
    mut parts: FrameParts,
    edges: [f32; 2],
) -> FrameParts {
    let [width, caption_trailing] = edges;
    let safe = cx.safe_area();
    let known = gate::known(&app.accounts);
    if let Some(g) = &app.gate {
        let signin = SignInModel {
            stage: g.stage.clone(),
            address: &app.address,
            default_instance: app.default_instance.as_deref(),
            known: &known,
            insets: Insets {
                keyboard: cx.keyboard_inset(),
                safe_bottom: safe[2],
                caption_trailing,
                reduced_motion: cx.is_reduced_motion(),
            },
        };
        parts.gate = Some(sign_in(t, &signin, address, size, gate::apply));
    }
    parts.drawer = app.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    // Why: the frame keeps its contents above the keyboard as well as the
    // system's safe area.
    parts.safe_area = [safe[0], safe[1], safe[2] + cx.keyboard_inset(), safe[3]];
    parts.width = width;
    parts.caption_trailing = caption_trailing;
    parts
}
