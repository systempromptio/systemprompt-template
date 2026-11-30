//! The live window, composed only of the theming session's views: the
//! sign-in gate over the frame until an account is signed in, then the
//! title bar, the sidebar of the project's sessions, the open session's
//! header, transcript and composer with the approval or question dock above
//! it (or the empty session with the composer centred), and the model picker
//! over all of it. The host builds their models; it draws nothing of its own.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use systemprompt_harness::client::screen::frame::{FrameModel, Route, TitleBarModel};
use systemprompt_harness::client::screen::governance::{
    Inputs, InstanceModel, InstanceName, SyncLine, instances,
};
use systemprompt_harness::client::screen::sidebar::{SidebarInput, SidebarModel, sidebar_model};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::{Tokens, UiTheme, current};
use systemprompt_ui_views::components::theme::rune_kit::TextInput;
use systemprompt_ui_views::composer::{Placement, composer, empty_session};
use systemprompt_ui_views::docks::{dock, with_composer};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameParts, HeaderParts, SidebarParts, SizeClass, TitleBarStatus, frame,
    session_header, sidebar, title_bar_height, titlebar,
};
use systemprompt_ui_views::pickers::{PickerKind, PickerList, PickerParts, model_items, picker};
use systemprompt_ui_views::signin::{Insets, SignInModel, sign_in};
use systemprompt_ui_views::transcript::transcript;

use super::intents::{self, C_HOST, D_HOST, P_HOST, T_HOST};
use super::{LiveApp, destinations, drive, gate};

/// The height of the bar the view draws as the window's own, which `main`
/// hands the platform layer, so the system draws its caption buttons over
/// that one row and no caption of its own above it (NF-23).
#[must_use]
pub fn title_bar(theme: &'static UiTheme) -> Option<f32> {
    Some(title_bar_height(theme.tokens(false)))
}

const SETTINGS: &str = "Settings";
const SETTINGS_OWED: &str = "Settings are not in this build yet";

const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

// Why: the views take plain lenses; named functions tie each borrow to the
// state it comes from.
fn address(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.address
}

fn search_field(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.search
}

fn drawer(s: &mut LiveApp) -> &mut DrawerState {
    &mut s.drawer
}

fn inspector(s: &mut LiveApp) -> &mut DrawerState {
    &mut s.inspector_drawer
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
    }

    #[must_use]
    pub fn sync_line(&self) -> SyncLine {
        self.active_instance()
            .map_or(SyncLine::SignedOut, |row| row.sync)
    }

    // Why: the destinations the instance states it does not admit, drawn
    // disabled with their reason, and Settings, which this window does not
    // have yet: listed where a person looks for it, saying so, and taking no
    // press (N11, N13).
    #[must_use]
    pub fn destinations(&self) -> Vec<Destination> {
        let mut listed = destinations::sidebar(&self.admissions.model());
        if !self.needs_sign_in() {
            listed.push(Destination {
                id: "settings".to_owned(),
                label: SETTINGS.to_owned(),
                icon: &kit_glyphs::GEAR,
                count: None,
                selected: false,
                unavailable: Some(SETTINGS_OWED.to_owned()),
            });
        }
        listed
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
    chips.picking_model = app.picker.kind() == Some(PickerKind::Model);
    if app.open.is_some() {
        let docked = composer(t, &chips, C_HOST, size, Placement::Docked);
        let stacked = with_composer(dock(t, &app.dock, size, D_HOST, false), docked);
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
    // Why: what the system's own window buttons take at each end of the
    // bar; a compact window stands for a phone, which has none.
    let chrome = cx.chrome_insets();
    let (window_controls, caption_trailing) = if size.is_compact() {
        (0.0, 0.0)
    } else {
        (chrome.leading, chrome.trailing)
    };
    let active = app.active_instance();
    let instance: Option<&InstanceName> = active.as_ref().map(|row| &row.name);
    // Why: only what this window wires is offered: the instance and its
    // sync line with its fix, and the project, whose switcher is the
    // system's folder dialog. The palette and the inspector are not part of
    // the live app, so they are left out, with their chords and palette
    // entries (N13).
    let status = TitleBarStatus {
        instance,
        sync: Some(active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync)),
        status_open: false,
        switcher: Some(false),
        palette: None,
        window_controls,
        inspector: None,
        key_review: false,
    };
    let needs = app.needs_sign_in();
    let name = app.project.as_deref().map(|p| {
        p.file_name()
            .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
    });
    let project = name.as_deref().zip(app.project.as_deref());
    let bar = TitleBarModel::new(open, project, usize::from(project.is_some()), needs);
    let search = TextInput::new(&app.search)
        .label(SEARCH)
        .placeholder(SEARCH_HINT)
        .width(None)
        .leading_icon(t.kit.glyph.search)
        .on_edit(search_field)
        .build(&t.kit)
        .key("search-field");
    let listed = app.destinations();
    let side = SidebarParts {
        destinations: &listed,
        search: Some(search),
        filter: None,
        status,
        signed_in: !needs,
        open,
        failed: app.list_failed.as_deref(),
    };
    let model = FrameModel::<()>::new(needs, app.gate.is_some(), open, &Route::Session, app.current());
    let (main, docked) = reading(app, t, size);
    let header = app.open.as_ref().map(|o| {
        let state = o.header();
        let head = HeaderParts {
            state: &state,
            session: &o.id,
        };
        session_header(t, &head, size, intents::frame)
    });
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, header, size, intents::frame),
        sidebar(t, &app.sidebar_rows(), side, size, intents::frame),
        main,
    );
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
            },
        };
        parts.gate = Some(sign_in(t, &signin, address, size, gate::apply));
    }
    parts.offers = status.offers();
    parts.composer = docked;
    parts.drawer = app.drawer;
    parts.inspector_drawer = app.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    // Why: the frame keeps its contents above the keyboard as well as the
    // system's safe area.
    parts.safe_area = [safe[0], safe[1], safe[2] + cx.keyboard_inset(), safe[3]];
    parts.width = width;
    parts.caption_trailing = caption_trailing;
    let events = FrameEvents {
        send: intents::frame,
        drawer,
        inspector,
    };
    drive::observe(app, cx);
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
