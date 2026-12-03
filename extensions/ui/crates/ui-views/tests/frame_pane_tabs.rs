// The pane's layer in the header's trail zone at the narrow pane widths:
// with the sidebar docked and the window's own buttons at the trailing end
// (three Windows caption buttons), every admitted tab is drawn whole inside
// the bar, none sits under Close, search, the status or the pane toggle,
// and a press on each sends SelectLayer with its key.

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, col, el, row};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::work::{
    ColumnDrag, Fit, Shown, WorkPane, back_control, close_control, forward_control,
};
use systemprompt_ui_views::frame::{
    BarExtras, FrameIntent, HeaderLayers, LayerTab, titlebar_updating,
};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, find, run, status, work};

const SIDE: f32 = 260.0;
// Why: three caption buttons of 46 points, as Windows draws them.
const CAPTION: f32 = 138.0;
const KEYS: [&str; 5] = [
    "pane.drive",
    "pane.brain",
    "pane.governance",
    "pane.inbox",
    "pane.details",
];

fn tabs() -> Vec<LayerTab> {
    vec![
        LayerTab::new(KEYS[0], "Drive")
            .glyph(&glyphs::FOLDER)
            .selected(true),
        LayerTab::new(KEYS[1], "Brain").glyph(&glyphs::SPARKLE),
        LayerTab::new(KEYS[2], "Governance").glyph(&kit_glyphs::SHIELD_CHECK),
        LayerTab::new(KEYS[3], "Inbox")
            .glyph(&kit_glyphs::INBOX)
            .badge(Some(3)),
        LayerTab::new(KEYS[4], "Details").glyph(&kit_glyphs::MONITOR),
    ]
}

fn bar<const PANE: u16>(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let pane_w = f32::from(PANE);
    let sidebar = Shown::Docked(SIDE);
    let pane = Shown::Docked(pane_w);
    let fit = Fit {
        sidebar,
        pane,
        chat: DESKTOP.0 - sidebar.taken() - pane.taken(),
    };
    let held = WorkPane::default();
    let layers = HeaderLayers {
        tabs: tabs(),
        lead: vec![
            back_control(t, &held, host.size, work),
            forward_control(t, &held, host.size, work),
        ],
        trail: vec![close_control(t, host.size, work)],
    };
    let mut layer = Vec::new();
    let extras = BarExtras {
        menu: None,
        update: None,
        centre: None,
        pane: Some(layers),
        drag: ColumnDrag::default(),
        caption_trailing: CAPTION,
        fit: Some(fit),
        layer: &mut layer,
    };
    let header = Some(col().key("stand-in-header").w_full());
    let top = titlebar_updating(
        t,
        (&host.titlebar_model(), &status(host)),
        header,
        extras,
        (host.size, apply),
    );
    let band = row()
        .key("band")
        .w_full()
        .child(
            col()
                .key("band-bar")
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(top),
        )
        .child(el().key("caption-controls").w(CAPTION).h_full());
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(band)
        .children(layer)
}

fn host() -> Host {
    let mut host = Host::new(BRAND, false);
    host.open = true;
    host.pane = true;
    host
}

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - 0.5 && b[0] < a[0] + a[2] - 0.5
}

fn check(view: fn(&Host, &mut Cx<Host>) -> El, pane: f32) {
    let mut rt = run(host(), view, DESKTOP);
    let titlebar = find(&rt, "titlebar").rect;
    let right = DESKTOP.0 - CAPTION;
    for key in KEYS {
        let tab = find(&rt, &format!("layer-{key}")).rect;
        assert!(tab[2] > 0.0, "{key} is drawn at pane {pane}: {tab:?}");
        assert!(
            tab[0] >= titlebar[0] - 0.5 && tab[0] + tab[2] <= right + 0.5,
            "{key} is inside the bar at pane {pane}: {tab:?}"
        );
        assert!(
            tab[1] >= titlebar[1] - 0.5 && tab[1] + tab[3] <= titlebar[1] + titlebar[3] + 0.5,
            "{key} is inside the row at pane {pane}: {tab:?}"
        );
        for other in ["work-close", "open-palette", "sync", "toggle-pane"] {
            let control = find(&rt, other).rect;
            assert!(
                !overlaps(tab, control),
                "{key} {tab:?} is under {other} {control:?} at pane {pane}"
            );
        }
    }
    for key in KEYS {
        Run::tap(&mut rt, &format!("layer-{key}"));
        rt.frame(0.0);
    }
    rt.update(|host, _| {
        let want: Vec<FrameIntent> = KEYS
            .iter()
            .map(|key| FrameIntent::SelectLayer((*key).to_owned()))
            .collect();
        assert_eq!(
            host.intents, want,
            "each press selects its tab at pane {pane}"
        );
    });
}

fn labelled(rt: &Runtime<Host>, key: &str) -> bool {
    let prefix = format!("layer-{key}");
    rt.elements()
        .iter()
        .any(|e| e.path.contains(&prefix) && e.path.ends_with("label"))
}

// Every icon-only control in the strip carries a name and a tooltip, and a
// tab keeps its words whenever the strip has the room for all of them.
#[test]
fn a_tab_keeps_its_label_when_there_is_room_and_its_name_when_there_is_not() {
    let roomy = run(host(), bar::<900>, DESKTOP);
    for key in KEYS {
        assert!(
            labelled(&roomy, key),
            "{key} lost its label with room to spare"
        );
    }
    let tight = run(host(), bar::<320>, DESKTOP);
    let names = ["Drive", "Brain", "Governance", "Inbox", "Details"];
    for (key, name) in KEYS.iter().zip(names) {
        let tab = find(&tight, &format!("layer-{key}"));
        let label = tab.label.as_deref().unwrap_or_default();
        assert!(
            label.contains(name),
            "{key} has no accessible name: {label:?}"
        );
        if !labelled(&tight, key) {
            let help = tab.help.as_deref().unwrap_or_default();
            assert!(help.contains(name), "{key} has no tooltip: {help:?}");
        }
    }
    for key in [
        "work-close",
        "open-palette",
        "sync",
        "toggle-pane",
        "toggle-sidebar",
    ] {
        let control = find(&tight, key);
        assert!(control.label.is_some(), "{key} has no accessible name");
        assert!(control.help.is_some(), "{key} has no tooltip");
    }
}

#[test]
fn every_pane_tab_is_whole_and_pressable_at_320() {
    check(bar::<320>, 320.0);
}

#[test]
fn every_pane_tab_is_whole_and_pressable_at_400() {
    check(bar::<400>, 400.0);
}

#[test]
fn every_pane_tab_is_whole_and_pressable_at_560() {
    check(bar::<560>, 560.0);
}
