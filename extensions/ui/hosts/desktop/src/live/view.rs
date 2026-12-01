//! The live window, composed only of the theming session's views: the
//! sign-in gate over the frame until an account is signed in, then the
//! shell (`shell`: the tab strip over Home or a session at Regular and
//! Wide, the title bar and the sidebar drawer at Compact), and the model
//! picker and the app menu over all of it. The host builds their models; it
//! draws nothing of its own.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use systemprompt_harness::client::screen::frame::{FrameModel, Route};
use systemprompt_harness::client::screen::governance::{
    Inputs, InstanceModel, SyncLine, instances,
};
use systemprompt_harness::client::screen::sidebar::{SidebarInput, SidebarModel, sidebar_model};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::components::theme::{Tokens, UiTheme, current};
use systemprompt_ui_views::components::theme::rune_kit::TextInput;
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameParts, SizeClass, TitleBarStatus, frame, title_bar_height,
};
use systemprompt_ui_views::components::motion::still_root;
use systemprompt_ui_views::pickers::{PickerKind, PickerList, PickerParts, model_items, picker};
use systemprompt_ui_views::signin::{Insets, SignInModel, sign_in};

use super::intents::{self, P_HOST};
use super::shell::{self, Shell, drawer_parts};
use super::{LiveApp, destinations, drive, gate, palette, projects};

// Why: the height of the bar the view draws as the window's own, which
// `main` hands the platform layer, so the system draws its caption buttons
// over that one row and no caption of its own above it (NF-23).
#[must_use]
pub fn title_bar(theme: &'static UiTheme) -> Option<f32> {
    Some(title_bar_height(theme.tokens(false)))
}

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
    TextInput::new(&app.search)
        .label(SEARCH)
        .placeholder(SEARCH_HINT)
        .width(None)
        .leading_icon(t.kit.glyph.search)
        .on_edit(search_field)
        .build(&t.kit)
        .key("search-field")
}

// Why: what this frame can afford (native bar N5, section 4.2): the window
// material only while Windows draws it (the backdrop accepted and the window
// focused) and nothing asks for less; the signature moments only off reduced
// motion, reduced transparency and the CPU renderer. Rune reports no battery
// saver, so that switch waits on it.
fn environment(cx: &Cx<LiveApp>) {
    use systemprompt_ui_views::components::environment::{self, Environment};
    use systemprompt_ui_views::components::theme::rune::RendererKind;
    environment::set(Environment::from_system(
        cx.window_backdrop().is_active(),
        crate::platform::window_focused(),
        cx.is_reduced_motion(),
        cx.system_reduced_transparency(),
        cx.renderer_kind() == RendererKind::Cpu,
    ));
}

pub fn view(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    environment(cx);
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
    // the command palette, and the details panel while a session is open;
    // elsewhere it is left out, with its chord and palette entry (N13).
    let status = TitleBarStatus {
        instance: active.as_ref().map(|row| &row.name),
        sync: Some(active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync)),
        status_open: false,
        switcher: Some(app.picker.kind() == Some(PickerKind::Project)),
        palette: Some(app.palette.is_open()),
        window_controls,
        inspector: app.inspector_offered().then_some(app.inspector),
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
    };
    let mut layer = Vec::new();
    let (parts, open) = if size.is_compact() {
        (drawer_parts(app, t, size, inputs), app.drawer.is_open())
    } else {
        (shell::tabbed(app, t, size, inputs, &mut layer), app.sidebar_open())
    };
    let model = FrameModel::<()>::new(needs, app.gate.is_some(), open, &Route::Session, app.current());
    let mut parts = finish(app, cx, t, size, parts, [width, caption_trailing]);
    parts.offers = status.offers();
    let entries = palette::entries(app, parts.offers, &listed);
    palette::layer(app, t, &entries, &mut layer);
    super::session_menu::delete_confirmation(app, t, &mut layer);
    layer.extend(super::toasts::region(app, t));
    let events = FrameEvents {
        send: intents::frame,
        drawer,
        inspector,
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
        .child(frame(t, &model, size, parts, events))
        .children(picker(t, &app.picker, pick, P_HOST))
        .children(layer)
}

// Why: what every shell shares: the sign-in gate over it, the drawers' states, motion, the safe area and the caption.
// `edges` is the window's width and what its own buttons take at the
// trailing edge.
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
    parts.inspector_drawer = app.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    // Why: the frame keeps its contents above the keyboard as well as the
    // system's safe area.
    parts.safe_area = [safe[0], safe[1], safe[2] + cx.keyboard_inset(), safe[3]];
    parts.width = width;
    parts.caption_trailing = caption_trailing;
    parts
}
