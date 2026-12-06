// How the open document lays out its room: the index as wide as it was
// last dragged (within its bounds, the default until then), its divider's
// drag and keys, and the bar stepping down by its width.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::drive::workspace::{
    BarStep, WorkspaceReport, bar_step, outline_range, outline_width,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_workspace_host::{WorkspaceApp, view};
use crate::views_support::{BRAND, find, has, run, tokens};

const DIVIDER: &str = "workspace-outline-divider";
const WINDOW: (f32, f32) = (1500.0, 800.0);

fn app(width: Option<u32>) -> WorkspaceApp {
    let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Regular, WINDOW);
    app.doc.panes.drawer = false;
    app.doc.panes.outline_width = width;
    app
}

fn open(width: Option<u32>) -> Runtime<WorkspaceApp> {
    run(app(width), view, WINDOW, false)
}

fn rail(rt: &Runtime<WorkspaceApp>) -> f32 {
    find(rt, "workspace-outline").rect[2]
}

fn sent(rt: &mut Runtime<WorkspaceApp>) -> Vec<WorkspaceReport> {
    crate::views_support::read(rt, |a| a.reports.clone())
}

fn centre(e: &ElementInfo) -> (f32, f32) {
    (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0)
}

fn drag_by(rt: &mut Runtime<WorkspaceApp>, travel: &[f32]) {
    let (x, y) = centre(&find(rt, DIVIDER));
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    for dx in travel {
        rt.pointer_move(x + dx, y);
        rt.frame(1.0 / 60.0);
    }
    let end = travel.last().copied().unwrap_or(0.0);
    rt.pointer_up(x + end, y);
    rt.frame(1.0 / 60.0);
    rt.settle_all();
}

fn key(rt: &mut Runtime<WorkspaceApp>, key: Key, shift: bool) {
    rt.update(|_, tx| tx.focus(DIVIDER.to_owned(), true));
    rt.frame(0.0);
    rt.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    });
    rt.frame(0.0);
}

fn resizes(intents: &[WorkspaceReport]) -> Vec<u32> {
    intents
        .iter()
        .filter_map(|i| match i {
            WorkspaceReport::ResizeOutline(px) => Some(*px),
            WorkspaceReport::SettleOutline => None,
        })
        .collect()
}

fn settles(intents: &[WorkspaceReport]) -> usize {
    intents
        .iter()
        .filter(|i| **i == WorkspaceReport::SettleOutline)
        .count()
}

#[test]
fn the_index_is_its_default_width_until_it_is_dragged() {
    let t = tokens(BRAND, false);
    let (_, _, default) = outline_range(t);
    let rt = open(None);
    assert!(
        (rail(&rt) - default).abs() < 0.5,
        "{} vs {default}",
        rail(&rt)
    );
    assert!(has(&rt, DIVIDER));
}

#[test]
fn a_kept_width_is_drawn_and_one_out_of_bounds_is_drawn_within_them() {
    let t = tokens(BRAND, false);
    let (least, greatest, default) = outline_range(t);
    let kept = f32::midpoint(least, greatest).round();
    assert!(
        (kept - default).abs() > 1.0,
        "a width that is not the default"
    );
    let rt = open(Some(kept as u32));
    assert!((rail(&rt) - kept).abs() < 0.5);
    assert!((rail(&open(Some(1))) - least).abs() < 0.5, "too narrow");
    assert!(
        (rail(&open(Some(100_000))) - greatest).abs() < 0.5,
        "too wide, as from another screen"
    );
    assert!((outline_width(t, Some(1)) - least).abs() < f32::EPSILON);
}

#[test]
fn the_divider_is_a_labelled_separator_beside_the_index() {
    let rt = open(None);
    let divider = find(&rt, DIVIDER);
    assert_eq!(divider.role, "separator");
    assert!(divider.label.unwrap_or_default().contains("Resize"));
    let rail = find(&rt, "workspace-outline").rect;
    assert!(
        divider.rect[0] >= rail[0] + rail[2] - 0.5,
        "it sits at the index's edge"
    );
}

#[test]
fn a_drag_resizes_the_index_as_it_moves_and_settles_once_at_the_end() {
    let t = tokens(BRAND, false);
    let (_, _, default) = outline_range(t);
    let mut rt = open(None);
    drag_by(&mut rt, &[10.0, 25.0, 40.0]);
    let intents = sent(&mut rt);
    let widths = resizes(&intents);
    assert!(widths.len() >= 3, "{widths:?}");
    assert_eq!(
        widths.last().copied(),
        Some((default + 40.0).round() as u32)
    );
    assert_eq!(settles(&intents), 1);
    assert!(
        (rail(&rt) - (default + 40.0).round()).abs() < 0.5,
        "the index is as wide as the drag left it"
    );
}

#[test]
fn a_drag_past_the_bounds_stops_at_them() {
    let t = tokens(BRAND, false);
    let (least, greatest, _) = outline_range(t);
    let mut rt = open(None);
    drag_by(&mut rt, &[-2000.0]);
    assert_eq!(
        resizes(&sent(&mut rt)).last().copied(),
        Some(least.round() as u32)
    );
    let mut rt = open(None);
    drag_by(&mut rt, &[2000.0]);
    assert_eq!(
        resizes(&sent(&mut rt)).last().copied(),
        Some(greatest.round() as u32)
    );
}

#[test]
fn the_arrow_keys_step_the_index_shift_steps_further_and_home_puts_it_back() {
    let t = tokens(BRAND, false);
    let (_, _, default) = outline_range(t);
    let mut rt = open(Some(300));
    key(&mut rt, Key::Right, false);
    key(&mut rt, Key::Right, true);
    key(&mut rt, Key::Home, false);
    let intents = sent(&mut rt);
    let widths = resizes(&intents);
    assert_eq!(widths.len(), 3);
    assert!(widths[0] > 300 && widths[1] > widths[0]);
    assert_eq!(widths[2], default.round() as u32);
    assert_eq!(settles(&intents), 3, "each key settles");
}

#[test]
fn the_bar_steps_down_as_the_window_narrows() {
    let t = tokens(BRAND, false);
    let em = t.kit.ty.ui.size;
    let steps: Vec<BarStep> = [90.0, 70.0, 50.0, 30.0]
        .iter()
        .map(|ems| bar_step(t, em * ems))
        .collect();
    assert_eq!(
        steps,
        [
            BarStep::Wide,
            BarStep::Medium,
            BarStep::Compact,
            BarStep::Narrow
        ]
    );
    assert!(BarStep::Narrow < BarStep::Compact && BarStep::Compact < BarStep::Medium);
    let chips: Vec<bool> = steps.iter().map(|s| s.badge()).collect();
    assert_eq!(
        chips,
        [true, true, true, false],
        "the chip goes at the narrowest"
    );
    let faces: Vec<usize> = steps.iter().map(|s| s.faces()).collect();
    assert_eq!(faces, [3, 2, 1, 1]);
}

#[test]
fn the_bar_keeps_fewer_faces_in_a_narrower_window() {
    let em = tokens(BRAND, false).kit.ty.ui.size;
    for (ems, both) in [(90.0, true), (70.0, true), (50.0, false)] {
        let window = (em * ems, 800.0);
        let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Regular, window);
        app.doc.panes.drawer = false;
        let rt = run(app, view, window, false);
        assert!(has(&rt, "face-u-ana"), "{ems} ems");
        assert_eq!(has(&rt, "face-u-bram"), both, "{ems} ems");
    }
}

#[test]
fn the_dividers_words_are_in_every_language() {
    let mut said = Vec::new();
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let mut app = app(None);
        app.doc.locale = locale;
        let rt = run(app, view, WINDOW, false);
        said.push(find(&rt, DIVIDER).label.unwrap_or_default());
    }
    assert!(said.iter().all(|words| !words.is_empty()));
    said.sort();
    said.dedup();
    assert_eq!(said.len(), 4, "one wording in each language");
}

#[test]
fn the_flyout_and_the_comment_controls_are_in_the_palette_in_every_language() {
    use systemprompt_ui_views::drive::workspace::{WorkspaceIntent, workspace_bindings};
    use systemprompt_ui_views::transcript::RowRef;
    let row = RowRef("t-1".to_owned());
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let table: Vec<WorkspaceIntent> = workspace_bindings(locale)
            .iter()
            .filter_map(|b| b.intent(Some(row.clone())))
            .collect();
        for wanted in [
            WorkspaceIntent::OpenOutline,
            WorkspaceIntent::CloseOutline,
            WorkspaceIntent::SelectThread(row.clone()),
            WorkspaceIntent::ClosePopup,
        ] {
            assert!(table.contains(&wanted), "{wanted:?} in {locale:?}");
        }
    }
}
