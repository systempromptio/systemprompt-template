// The header row's three zones over the three columns: the lead over a
// docked sidebar takes its width, the centre the conversation's and the
// trail the rest; a closed side's zone shrinks to its controls. The page's
// layer replaces the session header in the centre, and the pane's layer
// leads the trail; each tab is checked while selected, carries its count
// in its name, and a press sends SelectLayer with its key.

use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::work::{ColumnDrag, Fit, Shown};
use systemprompt_ui_views::frame::{
    BarExtras, FrameIntent, HeaderLayers, LayerTab, titlebar_updating,
};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, checked, find, has, run, status, width};

const SIDE: f32 = 260.0;
const PANE: f32 = 420.0;

fn fit(host: &Host) -> Fit {
    let sidebar = if host.open {
        Shown::Docked(SIDE)
    } else {
        Shown::Closed
    };
    let pane = if host.pane {
        Shown::Docked(PANE)
    } else {
        Shown::Closed
    };
    Fit {
        sidebar,
        pane,
        chat: DESKTOP.0 - sidebar.taken() - pane.taken(),
    }
}

fn bar(host: &Host, layers: Option<(HeaderLayers, HeaderLayers)>) -> El {
    let t = host.tokens();
    let mut layer = Vec::new();
    let (centre, pane) = match layers {
        Some((centre, pane)) => (Some(centre), Some(pane)),
        None => (None, None),
    };
    let extras = BarExtras {
        menu: None,
        update: None,
        centre,
        pane,
        drag: ColumnDrag::default(),
        caption_trailing: 0.0,
        fit: Some(fit(host)),
        layer: &mut layer,
    };
    let header = Some(col().key("stand-in-header").w_full());
    let top = titlebar_updating(
        t,
        &host.titlebar_model(),
        &status(host),
        header,
        extras,
        host.size,
        apply,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(top)
        .children(layer)
}

fn zoned(host: &Host, _: &mut Cx<Host>) -> El {
    bar(host, None)
}

fn layered(host: &Host, _: &mut Cx<Host>) -> El {
    let page = HeaderLayers {
        tabs: vec![
            LayerTab::new("settings.general", "General").selected(true),
            LayerTab::new("settings.account", "Account"),
        ],
        ..HeaderLayers::default()
    };
    let pane = HeaderLayers {
        tabs: vec![
            LayerTab::new("pane.inbox", "Inbox")
                .badge(Some(3))
                .selected(true),
            LayerTab::new("pane.details", "Details").badge(Some(0)),
        ],
        ..HeaderLayers::default()
    };
    bar(host, Some((page, pane)))
}

fn host(sidebar: bool, pane: bool) -> Host {
    let mut host = Host::new(BRAND, false);
    host.open = sidebar;
    host.pane = pane;
    host
}

#[test]
fn the_zones_line_up_with_docked_columns() {
    let rt = run(host(true, true), zoned, DESKTOP);
    let fit = fit(&host(true, true));
    let lead = find(&rt, "bar-lead");
    let centre = find(&rt, "bar-centre");
    let trail = find(&rt, "bar-trail");
    let side = fit.sidebar.taken();
    assert!((width(&lead) - side).abs() < 0.5, "lead {:?}", lead.rect);
    assert!(
        (centre.rect[0] - side).abs() < 0.5,
        "centre {:?}",
        centre.rect
    );
    assert!(
        (width(&centre) - fit.chat).abs() < 0.5,
        "centre {:?}",
        centre.rect
    );
    assert!(
        (trail.rect[0] - (side + fit.chat)).abs() < 0.5,
        "the trail starts at the pane's edge: {:?}",
        trail.rect
    );
    for key in ["brand-mark", "toggle-sidebar"] {
        assert!(find(&rt, key).rect[0] < side, "{key} is over the sidebar");
    }
    for key in ["open-palette", "sync", "toggle-pane"] {
        assert!(
            find(&rt, key).rect[0] >= trail.rect[0] - 0.5,
            "{key} is over the pane"
        );
    }
}

#[test]
fn closed_sides_shrink_their_zones_to_their_controls() {
    let rt = run(host(false, false), zoned, DESKTOP);
    let lead = find(&rt, "bar-lead");
    let trail = find(&rt, "bar-trail");
    assert!(width(&lead) < SIDE, "lead {:?}", lead.rect);
    assert!(width(&trail) < PANE, "trail {:?}", trail.rect);
    assert!(
        find(&rt, "bar-centre").rect[0] <= lead.rect[0] + width(&lead) + 0.5,
        "the centre follows the lead's controls"
    );
    assert!(
        has(&rt, "stand-in-header"),
        "the session header fills the centre"
    );
}

#[test]
fn the_layers_take_the_centre_and_lead_the_trail() {
    let mut rt = run(host(true, true), layered, DESKTOP);
    assert!(
        !has(&rt, "stand-in-header"),
        "the page's layer replaces the header"
    );
    assert!(find(&rt, "page-layers").rect[0] >= find(&rt, "bar-centre").rect[0] - 0.5);
    let trail = find(&rt, "bar-trail");
    let tabs = find(&rt, "pane-layers");
    assert!(tabs.rect[0] >= trail.rect[0] - 0.5);
    assert!(tabs.rect[0] < find(&rt, "open-palette").rect[0]);
    assert_eq!(checked(&rt, "layer-settings.general"), Some(true));
    assert_eq!(checked(&rt, "layer-settings.account"), Some(false));
    assert_eq!(
        find(&rt, "layer-pane.inbox").label.as_deref(),
        Some("Inbox, 3")
    );
    assert_eq!(
        find(&rt, "layer-pane.details").label.as_deref(),
        Some("Details"),
        "a count of nothing draws no badge"
    );
    Run::tap(&mut rt, "layer-settings.account");
    rt.frame(0.0);
    Run::tap(&mut rt, "layer-pane.details");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [
                FrameIntent::SelectLayer("settings.account".to_owned()),
                FrameIntent::SelectLayer("pane.details".to_owned()),
            ]
        );
    });
}
