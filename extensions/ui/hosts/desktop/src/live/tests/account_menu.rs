//! The account menu at the sidebar's foot: closed at launch, drawn into the
//! window's layer from the compact sidebar while open, and each choice routed
//! as its own control is: Settings to the account section, Switch instance
//! to the sign-in's instance step, Sign out to the harness client.

use systemprompt_harness::client::screen::governance::{Fix, SyncLine};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::col;
use systemprompt_ui_views::frame::{FrameIntent, SizeClass, TitleBarStatus};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::signin::SignInStage;

use super::super::shell::{Shell, parts};
use super::super::{Effect, intents};
use super::signed_in;

#[test]
fn the_menu_s_choices_go_where_their_own_controls_go() {
    let mut app = signed_in();
    assert!(!app.account_menu);
    intents::frame(&mut app, FrameIntent::OpenInstance);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Account));
    intents::frame(&mut app, FrameIntent::FixSync(Fix::SignIn));
    let instance = SignInStage::Instance {
        checking: false,
        problem: None,
    };
    assert_eq!(app.gate.as_ref().map(|g| g.stage.clone()), Some(instance));
    app.gate = None;
    app.take_effects();
    intents::frame(&mut app, FrameIntent::SignOut);
    assert!(matches!(&app.take_effects()[..], [Effect::SignOut(_)]));
}

#[test]
fn an_open_menu_is_drawn_into_the_frame_s_layer() {
    let mut app = signed_in();
    app.account_menu = true;
    app.drawer.open();
    let t = current().tokens(false);
    let listed = app.destinations();
    let active = app.active_instance();
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: active.as_ref().map(|row| &row.name),
        sync: Some(SyncLine::SignedOut),
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: None,
        key_review: false,
    };
    let shell = Shell {
        status,
        project: None,
        search: col(),
        destinations: &listed,
        signed_in: true,
        reduced_motion: true,
        width: 400.0,
        caption_trailing: 0.0,
    };
    let mut layer = Vec::new();
    let drawn = parts(&app, t, SizeClass::Compact, shell, &mut layer);
    assert!(drawn.pane.is_none(), "the pane is closed");
    assert_ne!(layer.len(), 0);
}
