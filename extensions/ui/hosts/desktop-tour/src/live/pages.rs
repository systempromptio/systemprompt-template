//! The live tour's pages: Settings and each destination opened in the
//! working pane as the sidebar opens them, a Brain switched off, and the
//! menu bar's View menu cascading from the sidebar's app menu.

use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_desktop::live::destinations::brain::BrainEvent;
use systemprompt_ui_desktop::live::destinations::{brain, governance};
use systemprompt_ui_desktop::live::{Event, LiveApp, intents, work};
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{FrameIntent, MenuId};

use super::{Observed, settled, signed_in};

// Why: a destination opened in the working pane as the sidebar opens it;
// one the instance does not admit stays shut, and the scene says so.
fn destination(o: &Observed, view: DestinationView) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    work::open_destination(&mut app, view);
    if !work::shows(&app, view) {
        return Err(format!("the instance does not admit {}", work::id_of(view)));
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
    destination(o, DestinationView::Inbox)
}

pub(super) fn brain_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Brain)
}

pub(super) fn governance_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Governance)
}

pub(super) fn drive_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Drive)
}

// Why: a destination the instance admits but refuses to open, here a Brain
// switched off: the sidebar lists it disabled with its reason and the
// working pane, opened on it, says why.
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
    work::open_destination(&mut app, DestinationView::Brain);
    Ok(settled(app))
}

// Why: Governance opened from home, where no session is open, so the page
// has no session's rules to show.
pub(super) fn governance_alone(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    work::open_destination(&mut app, DestinationView::Governance);
    if !governance::is_open(&app) {
        return Err(format!("the instance does not admit {}", governance::ID));
    }
    if app.current().is_some() || app.governance.session.is_some() {
        return Err("a session is open".to_owned());
    }
    Ok(settled(app))
}

// Why: at Regular the menu bar's titles are not drawn, so its View menu
// is open where it cascades from the sidebar's app menu.
pub(super) fn menu_bar(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    app.app_menu = true;
    app.menubar = Some(MenuId::View.key().to_owned());
    Ok(settled(app))
}
