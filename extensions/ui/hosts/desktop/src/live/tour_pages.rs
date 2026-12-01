//! The live tour's pages: Settings and each destination opened as the
//! sidebar opens them, a Brain switched off with the app menu open, and
//! the chrome's layouts: the side tabs, and the menu bar's View menu
//! cascading from the app menu.

use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_views::frame::{FrameIntent, MenuId, TabLayout};

use super::destinations::brain::BrainEvent;
use super::destinations::{brain, drive, governance, notifications};
use super::tour::{Observed, settled, signed_in};
use super::{Event, LiveApp, Page, intents};

// Why: a destination's page opened as the sidebar opens it; one the
// instance does not admit stays shut, and the scene says so.
fn destination(o: &Observed, id: &str, open: fn(&mut LiveApp)) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    open(&mut app);
    if !matches!(&app.page, Page::Destination(at) if at == id) {
        return Err(format!("the instance does not admit {id}"));
    }
    Ok(settled(app))
}

pub(super) fn settings_page(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    app.open_settings(None);
    if !app.settings_open() {
        return Err("Settings did not open".to_owned());
    }
    Ok(settled(app))
}

pub(super) fn notifications_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, notifications::ID, notifications::open)
}

pub(super) fn brain_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, brain::ID, brain::open)
}

pub(super) fn governance_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, governance::ID, governance::open)
}

pub(super) fn drive_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, drive::ID, drive::open)
}

// Why: a destination the instance admits but refuses to open, here a Brain
// switched off, with the app menu open where it is listed disabled with
// its reason.
pub(super) fn brain_off(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    if !brain::admitted(&app) {
        return Err(format!("the instance does not admit {}", brain::ID));
    }
    let feed = BrainFeed {
        status: BrainStatus::Disabled,
        ..app.brain.feed
    };
    app.on(Event::Brain(BrainEvent::Feed(feed)));
    if app.brain.availability(true) != Availability::Disabled {
        return Err("the Brain did not read as switched off".to_owned());
    }
    app.app_menu = true;
    Ok(settled(app))
}

// Why: Governance opened from home, where no session is open, so the page
// has no session's rules to show.
pub(super) fn governance_alone(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    governance::open(&mut app);
    if !governance::is_open(&app) {
        return Err(format!("the instance does not admit {}", governance::ID));
    }
    if app.current().is_some() || app.governance.session.is_some() {
        return Err("a session is open".to_owned());
    }
    Ok(settled(app))
}

// Why: the person's side tabs, the strip open at the leading edge.
pub(super) fn side_tabs(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::SetTabLayout(TabLayout::SideTabs));
    if app.layout().tabs != TabLayout::SideTabs {
        return Err("the side tabs were not chosen".to_owned());
    }
    Ok(settled(app))
}

// Why: at Regular the menu bar's titles are not drawn, so its View menu
// is open where it cascades from the app menu.
pub(super) fn menu_bar(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    app.app_menu = true;
    app.menubar = Some(MenuId::View.key().to_owned());
    Ok(settled(app))
}
