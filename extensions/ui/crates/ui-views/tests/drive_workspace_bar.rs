// The workspace bar with the drawer open at the widths the centre takes
// beside it: no two of the bar's parts overlap, every part lies inside the
// bar, the name stays inside its slot, the format chip goes only at the
// narrowest and the mode switch stays inside the window.

use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Runtime};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::drive::workspace::{WorkspaceParts, drive_workspace_centre};
use systemprompt_ui_views::editor::DocSave;
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_workspace_host::{HOST, WorkspaceApp};
use crate::views_support::{BRAND, find, run};

const WIDTHS: [f32; 4] = [640.0, 720.0, 900.0, 1200.0];
const LONG: &str = "Supplier contract for the northern warehouses, renewal terms and appendices";
const SLACK: f32 = 0.5;

fn view(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let parts = WorkspaceParts {
        drawer: &app.drawer,
        popup: &app.popup,
        note: &app.note,
        reply: &app.reply,
        size: app.size,
        width: app.width,
    };
    root(
        drive_workspace_centre(t, &app.doc, parts, HOST, &mut layer),
        layer,
    )
}

fn open(width: f32) -> Runtime<WorkspaceApp> {
    let window = (width, 800.0);
    let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Regular, window);
    app.doc.name = LONG.to_owned();
    app.doc.panes.drawer = true;
    app.doc.save = Some(DocSave::Saved);
    run(app, view, window, false)
}

fn parts(rt: &Runtime<WorkspaceApp>, bar: &ElementInfo) -> Vec<ElementInfo> {
    let lead = format!("{}/", bar.path);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref() != Some("spacer"))
        .filter(|e| {
            e.path
                .strip_prefix(lead.as_str())
                .is_some_and(|rest| !rest.is_empty() && !rest.contains('/'))
        })
        .filter(|e| e.rect[2] > SLACK)
        .collect()
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - SLACK
        && inner[1] >= outer[1] - SLACK
        && inner[0] + inner[2] <= outer[0] + outer[2] + SLACK
        && inner[1] + inner[3] <= outer[1] + outer[3] + SLACK
}

fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] + SLACK < b[0] + b[2]
        && b[0] + SLACK < a[0] + a[2]
        && a[1] + SLACK < b[1] + b[3]
        && b[1] + SLACK < a[1] + a[3]
}

#[test]
fn the_bar_parts_never_overlap_and_stay_inside_the_bar_at_every_width() {
    for width in WIDTHS {
        let rt = open(width);
        let bar = find(&rt, "workspace-bar");
        assert!(
            inside(bar.rect, [0.0, 0.0, width, 800.0]),
            "{width}: bar {:?}",
            bar.rect
        );
        let drawn = parts(&rt, &bar);
        assert!(drawn.len() >= 6, "{width}: {} parts", drawn.len());
        for (i, a) in drawn.iter().enumerate() {
            assert!(
                inside(a.rect, bar.rect),
                "{width}: {:?} {:?} leaves the bar {:?}",
                a.key,
                a.rect,
                bar.rect
            );
            for b in &drawn[i + 1..] {
                assert!(
                    !meet(a.rect, b.rect),
                    "{width}: {:?} {:?} meets {:?} {:?}",
                    a.key,
                    a.rect,
                    b.key,
                    b.rect
                );
            }
        }
        let slot = find(&rt, "name-slot");
        let name = find(&rt, "workspace-title");
        assert!(
            inside(name.rect, slot.rect),
            "{width}: name {:?} slot {:?}",
            name.rect,
            slot.rect
        );
        let group = find(&rt, "workspace-mode-group");
        assert!(
            inside(group.rect, [0.0, 0.0, width, 800.0]),
            "{width}: mode {:?}",
            group.rect
        );
    }
}

#[test]
fn the_format_chip_goes_only_at_the_narrowest() {
    let has_chip = |width: f32| {
        let rt = open(width);
        let bar = find(&rt, "workspace-bar");
        parts(&rt, &bar)
            .iter()
            .any(|e| e.key.as_deref() == Some("badge"))
    };
    assert!(!has_chip(WIDTHS[0]), "the chip goes at 640");
    for width in &WIDTHS[1..] {
        assert!(has_chip(*width), "the chip shows at {width}");
    }
}
