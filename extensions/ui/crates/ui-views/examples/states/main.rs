//! The sign-in, settings, governance and inbox views in each of their
//! states inside the real frame, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example states -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size `WxH`]
//! The size class follows `--size`; other flags go to Rune's tooling parser.

mod data;
mod scenes;
mod session;

use scenes::{CLASS, Demo, Page, SCENES, WIDTH};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncFailure, SyncLine};
use systemprompt_ui_screens::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El, TextEdit, col};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::composer::{ComposerHost, ComposerIntent, Placement, composer};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameIntent, FrameParts, HeaderParts, SidebarParts, SizeClass,
    TitleBarStatus, frame, session_header, sidebar, titlebar, work,
};
use systemprompt_ui_views::governance::{GovernanceIntent, PageLoad, detail};
use systemprompt_ui_views::notifications::{NotificationIntent, inbox, toasts};
use systemprompt_ui_views::settings::{
    SettingsHost, SettingsIntent, SettingsModel, SettingsOffers, settings,
};
use systemprompt_ui_views::signin::{Insets, SignInIntent, SignInModel, sign_in};
use systemprompt_ui_views::transcript::{TranscriptHost, TranscriptIntent, transcript};

const TITLE: &str = "Settings, sign-in, governance and inbox views";
const SIZE: (f32, f32) = (1280.0, 800.0);

fn frame_send(_: &mut Demo, _: FrameIntent) {}
fn signin_send(_: &mut Demo, _: SignInIntent) {}
fn settings_send(_: &mut Demo, _: SettingsIntent) {}
fn governance_send(_: &mut Demo, _: GovernanceIntent) {}
fn inbox_send(_: &mut Demo, _: NotificationIntent) {}
const fn open_toast(_: &mut Demo, _: u64) {}
fn transcript_send(_: &mut Demo, _: TranscriptIntent) {}
fn composer_send(_: &mut Demo, _: ComposerIntent) {}

const T_HOST: TranscriptHost<Demo> = TranscriptHost {
    read: |s| &s.transcript,
    write: |s| &mut s.transcript,
    send: transcript_send,
};

const C_HOST: ComposerHost<Demo> = ComposerHost {
    state: |s| &mut s.composer,
    send: composer_send,
    offers: systemprompt_ui_views::composer::ComposerOffers::ALL,
};

// Why: an offline scene says so through the frame's sync state, not the page.
fn offline(state: &Demo) -> bool {
    match state.page {
        Page::Settings => state.settings_load == PageLoad::Offline,
        Page::Inbox => state.inbox_offline,
        Page::Governance => state.governance.load == PageLoad::Offline,
        Page::SignIn => false,
    }
}

fn destinations(page: Page) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count, selected| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected,
        unavailable: None,
    };
    vec![
        d(
            "approvals",
            "Approvals",
            &kit_glyphs::SHIELD_CHECK,
            Some(1),
            false,
        ),
        d(
            "inbox",
            "Inbox",
            &kit_glyphs::INBOX,
            Some(3),
            page == Page::Inbox,
        ),
        d("drive", "Drive", &glyphs::FOLDER, None, false),
        d("brain", "Brain", &glyphs::SPARKLE, None, false),
        d(
            "settings",
            "Settings",
            &kit_glyphs::GEAR,
            None,
            page == Page::Settings,
        ),
    ]
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn view(state: &Demo, cx: &mut Cx<Demo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: Some(&instance),
        sync: Some(if offline(state) {
            SyncLine::Failed {
                ago: Ago::Minutes(5),
                kind: SyncFailure::Unreachable,
            }
        } else {
            SyncLine::Synced {
                ago: Ago::Minutes(5),
            }
        }),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        window_controls: if size.is_compact() {
            0.0
        } else {
            cx.titlebar_inset()
        },
        pane: (state.page == Page::Governance).then_some(true),
        key_review: true,
    };
    let signed_in = state.page != Page::SignIn;
    // Why: while signed out the gate is the whole window; the sidebar is empty.
    let open = !size.is_compact() && signed_in;
    let bar = TitleBarModel {
        sidebar_open: open,
        project: None,
        projects: 1,
        signed_in,
    };
    let dest = destinations(state.page);
    let extent = SidebarParts {
        destinations: &dest,
        search: None,
        filter: None,
        status,
        signed_in,
        open,
        failed: None,
    };
    let rows = state.sessions.sidebar(state.page == Page::Governance);
    let saves = state.saves.clone();
    let main = match state.page {
        Page::Settings => {
            let model = SettingsModel {
                offers: SettingsOffers::default(),
                section: state.section,
                load: state.settings_load.clone(),
                account: &data::account(),
                models: &data::models(),
                default_model: Some(systemprompt_ui_views::transcript::RowRef(
                    "sonnet".to_owned(),
                )),
                rules: &data::rules(),
                catalog: &systemprompt_ui_views::settings::SettingsCatalog::default(),
                draft: &state.draft,
                theme: state.theme,
                brand: Embedded::Systemprompt,
                about: &data::about(),
                search: &state.search,
                saves: &saves,
                reduced_motion: cx.is_reduced_motion(),
            };
            let host = SettingsHost {
                send: settings_send,
                governance: governance_send,
                permission: |s: &mut Demo| &mut s.draft.permission,
                pattern: |s: &mut Demo| &mut s.draft.pattern,
                search: |s: &mut Demo| &mut s.search,
            };
            settings(t, &model, size, host)
        },
        Page::Inbox => col()
            .key("inbox-page")
            .w_full()
            .h_full()
            .child(inbox(t, &state.inbox, size, inbox_send))
            .child(toasts(
                t,
                &state.toasts,
                |s: &mut Demo| &mut s.toasts,
                open_toast,
            )),
        Page::Governance => transcript(t, &state.transcript, T_HOST, size),
        Page::SignIn => col().key("home"),
    };
    let header = session::header();
    let head = (state.page == Page::Governance).then(|| {
        let head = HeaderParts {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            state: &header,
            session: state.sessions.open(),
        };
        session_header(t, &head, size, frame_send)
    });
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), head, size, frame_send),
        sidebar(t, &rows, extent, size, frame_send),
        main,
    );
    if state.page == Page::SignIn {
        let model = SignInModel {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            stage: state.stage.clone(),
            address: &state.address,
            known: &data::known(),
            default_instance: None,
            insets: Insets::default(),
        };
        parts.gate = Some(sign_in(
            t,
            &model,
            |s: &mut Demo| -> &mut TextEdit { &mut s.address },
            size,
            signin_send,
        ));
    }
    if state.page == Page::Governance {
        parts.composer = Some(composer(
            t,
            &state.composer,
            C_HOST,
            size,
            Placement::Docked,
        ));
        parts.pane = Some(detail(t, &state.governance, size, governance_send));
    }
    parts.offers = status.offers();
    parts.drawer = state.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    let want = |open, width| work::SideWant { open, width };
    let pane = want(state.page == Page::Governance, work::PANE_DEFAULT);
    parts.fit = work::fit(
        width,
        want(open, work::sidebar_default(t)),
        pane,
        work::Side::Pane,
    );
    parts.columns = state.columns;
    let model = FrameModel::<()> {
        gated: state.page == Page::SignIn,
        sidebar_open: open,
        main: match state.page {
            Page::Settings => MainArea::Settings { page: None },
            Page::Governance => MainArea::Session(state.sessions.open().clone()),
            Page::SignIn | Page::Inbox => MainArea::Home,
        },
    };
    let events = FrameEvents {
        send: frame_send,
        drawer: |s: &mut Demo| &mut s.drawer,
        work: |_: &mut Demo, _: work::WorkIntent| {},
        columns: |s: &mut Demo| &mut s.columns,
    };
    frame(t, &model, size, parts, events)
}

fn main() {
    let mut brand = Embedded::Systemprompt;
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--size" {
            let size = args.next().unwrap_or_default();
            if let Some(width) = size.split('x').next().and_then(|w| w.parse::<f32>().ok()) {
                CLASS.get_or_init(|| SizeClass::from_width(width));
                WIDTH.get_or_init(|| width);
            }
            rest.push(arg);
            rest.push(size);
        } else if arg == "--brand" {
            brand = args
                .next()
                .and_then(|id| Embedded::from_id(&id))
                .unwrap_or(brand);
        } else {
            rest.push(arg);
        }
    }
    let theme = UiTheme::embedded(brand);
    install(theme);
    App::new(AppSpec::<Demo> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, Demo::default, view)
    })
    .args(rest)
    .run();
}
