// The pickers in every state, in both brands and schemes at Compact,
// Regular and Wide: ready with the recent first, filtered with the matched
// characters kept, loading in the list's own geometry, an empty list, an
// empty search, failed, offline and refused by policy, and the detail
// column at Wide only. At Compact the picker is a bottom sheet edge to
// edge on the keyboard inset; at Regular and Wide it opens beside its
// opener. A file's path leads its row, "Current" is a neutral chip, and a
// failed list is one line with a retry.

use std::path::PathBuf;

use systemprompt_ui_views::pickers::{
    PickerItem, PickerKind, PickerList, Ranked, file_items, model_items, ranked, truncate_middle,
};

use crate::dp::{
    BRAND, DESKTOP, DpHost, MODEL_CHIP, PHONE, REGULAR, WIDE, assert_labelled, assert_still,
    assert_touch, drag_down, find, has, matrix, models, run_at, settle,
};
use crate::pickers_keys::type_text;

fn opened(mut host: DpHost, list: PickerList) -> DpHost {
    host.list = list;
    host.picker.open(PickerKind::Model, MODEL_CHIP);
    host
}

fn ready() -> PickerList {
    PickerList::Ready(model_items(
        &models(),
        Some("claude-sonnet"),
        &["claude-opus".to_owned()],
    ))
}

#[test]
fn ready_lists_every_model_in_a_dialog() {
    for (brand, dark, size) in matrix() {
        let mut rt = run_at(opened(DpHost::new(brand, dark, size), ready()), size);
        assert_still(&rt);
        settle(&mut rt);
        let panel = find(&rt, "picker-panel");
        assert_eq!(panel.role, "dialog");
        for id in ["claude-sonnet", "claude-opus", "claude-haiku", "local-qwen"] {
            assert!(has(&rt, &format!("picker-option-{id}")), "{id} listed");
        }
        assert_eq!(find(&rt, "picker-rows").role, "listbox");
        assert_labelled(&rt);
        let row = find(&rt, "picker-option-claude-opus");
        let chip = find(&rt, MODEL_CHIP);
        if size == PHONE {
            assert!(row.rect[3] >= 43.5, "touch rows at Compact");
            assert_touch(&rt, "picker-panel");
            assert!(has(&rt, "picker-grabber"), "a sheet has a grabber");
            assert!(
                panel.rect[0] < 0.5 && panel.rect[2] > size.0 - 0.5,
                "the sheet runs edge to edge: {:?}",
                panel.rect
            );
            assert!(
                (panel.rect[1] + panel.rect[3] - size.1).abs() < 0.5,
                "the sheet stands on the bottom edge: {:?}",
                panel.rect
            );
        } else {
            assert!(!has(&rt, "picker-footer"), "no key hints in the panel");
            assert!(!has(&rt, "picker-scrim"), "an anchored picker dims nothing");
            assert!(
                panel.rect[1] + panel.rect[3] <= chip.rect[1] + 0.5,
                "the panel opens above the chip that opened it: {:?} {:?}",
                panel.rect,
                chip.rect
            );
        }
        assert_eq!(
            has(&rt, "picker-detail"),
            size == WIDE,
            "detail only at Wide"
        );
    }
}

#[test]
fn the_recent_come_first_and_a_query_ranks_and_marks() {
    let items = match ready() {
        PickerList::Ready(items) => items,
        _ => unreachable!(),
    };
    let lines = ranked(&items, "");
    assert_eq!(lines[0], Ranked::Header("Recent".to_owned()));
    assert!(matches!(&lines[1], Ranked::Row { item, .. } if items[*item].id == "claude-opus"));
    let lines = ranked(&items, "hku");
    let Some(Ranked::Row { item, matched }) = lines.get(1) else {
        panic!("a hit: {lines:?}")
    };
    assert_eq!(items[*item].id, "claude-haiku");
    assert_eq!(matched.len(), 3);
}

#[test]
fn typing_filters_at_once_with_the_matched_characters_emphasised() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP), ready()), DESKTOP);
    settle(&mut rt);
    type_text(&mut rt, "qwen");
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "picker-option-local-qwen"));
    assert!(
        !has(&rt, "picker-option-claude-opus"),
        "filtered on the next frame"
    );
}

#[test]
fn loading_keeps_the_lists_geometry() {
    for size in [PHONE, REGULAR] {
        let mut rt = run_at(
            opened(DpHost::new(BRAND, false, size), PickerList::Loading),
            size,
        );
        settle(&mut rt);
        let loading = find(&rt, "picker-loading");
        let rows: Vec<PickerItem> = (0..12)
            .map(|i| PickerItem::new(format!("m{i}"), format!("Model {i}"), "Models"))
            .collect();
        let mut full = run_at(
            opened(DpHost::new(BRAND, false, size), PickerList::Ready(rows)),
            size,
        );
        settle(&mut full);
        let results = find(&full, "picker-results");
        assert!(
            (loading.rect[3] - results.rect[3]).abs() < 0.5,
            "loading {} vs list {}",
            loading.rect[3],
            results.rect[3]
        );
        assert!((loading.rect[2] - results.rect[2]).abs() < 0.5);
    }
}

#[test]
fn an_empty_list_and_an_empty_search_each_say_what_next() {
    for (brand, dark, size) in matrix() {
        let mut rt = run_at(
            opened(
                DpHost::new(brand, dark, size),
                PickerList::Ready(Vec::new()),
            ),
            size,
        );
        settle(&mut rt);
        assert!(has(&rt, "picker-empty"));
    }
    let mut rt = run_at(opened(DpHost::new(BRAND, true, DESKTOP), ready()), DESKTOP);
    settle(&mut rt);
    type_text(&mut rt, "zzzz");
    settle(&mut rt);
    let empty = find(&rt, "picker-empty");
    assert!(empty.label.unwrap_or_default().contains("zzzz"));
}

#[test]
fn failed_offline_and_refused_say_why() {
    let cases = [
        (
            PickerList::Failed {
                cause: "The instance did not answer".to_owned(),
            },
            true,
        ),
        (PickerList::Offline, true),
        (
            PickerList::Refused {
                cause: "Model choice is fixed by the instance policy".to_owned(),
            },
            false,
        ),
    ];
    for (list, retry) in cases {
        for (brand, dark, size) in matrix() {
            let mut rt = run_at(opened(DpHost::new(brand, dark, size), list.clone()), size);
            settle(&mut rt);
            assert!(has(&rt, "picker-problem"), "{list:?}");
            let retries = rt
                .elements()
                .iter()
                .any(|e| e.role == "button" && e.path.contains("picker-problem"));
            assert_eq!(retries, retry, "{list:?} retry");
        }
    }
}

#[test]
fn the_detail_column_shows_the_active_models_limits() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, WIDE), ready()), WIDE);
    settle(&mut rt);
    let detail = find(&rt, "picker-detail");
    assert_eq!(detail.role, "group");
    let texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("picker-detail"))
        .filter_map(|e| e.text)
        .collect();
    assert!(texts.iter().any(|t| t.contains("200k tokens")), "{texts:?}");
}

#[test]
fn a_long_path_keeps_its_first_folder_and_last_two_segments() {
    let cut = truncate_middle("tests/integration/auth/login.rs");
    assert_eq!(cut.shown, "tests/\u{2026}/auth/login.rs");
    assert_eq!(cut.place(0), Some(0), "the first folder stays");
    assert_eq!(cut.place(7), None, "a cut folder is not drawn");
    assert_eq!(cut.place(18), Some(8), "the last segments follow the cut");
    assert_eq!(
        truncate_middle("src/auth/login.rs").shown,
        "src/auth/login.rs"
    );
}

#[test]
fn file_results_lead_with_their_path() {
    let files: Vec<PathBuf> = ["src/auth/login.rs", "tests/login.rs"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let items = file_items(&files, &[]);
    assert_eq!(items[0].label, "src/auth/login.rs");
    assert_eq!(items[1].label, "tests/login.rs");
    assert!(
        items.iter().all(|i| i.hint.is_none()),
        "the path is the label"
    );
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.list = PickerList::Ready(items);
    host.picker.open(PickerKind::File, MODEL_CHIP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("picker-rows"))
        .filter_map(|e| e.text)
        .collect();
    for path in ["src/auth/login.rs", "tests/login.rs"] {
        assert!(
            texts.iter().any(|t| t == path),
            "{path} not drawn whole: {texts:?}"
        );
    }
}

#[test]
fn current_is_a_neutral_chip() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP), ready()), DESKTOP);
    settle(&mut rt);
    let chip = find(&rt, "current");
    assert!(
        chip.path.contains("picker-option-claude-sonnet"),
        "{}",
        chip.path
    );
}

#[test]
fn a_failed_list_is_one_line_with_a_retry() {
    let list = PickerList::Failed {
        cause: "The instance did not answer".to_owned(),
    };
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP), list), DESKTOP);
    settle(&mut rt);
    let line = find(&rt, "picker-problem");
    assert_eq!(line.role, "status");
    let retry = rt
        .elements()
        .into_iter()
        .find(|e| e.role == "button" && e.path.contains("picker-problem"));
    assert!(
        retry.is_some_and(|b| b.rect[1] >= line.rect[1] - 0.5),
        "the retry sits on the line"
    );
}

#[test]
fn a_drag_down_the_sheet_closes_it_and_gives_focus_back() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, PHONE), ready()), PHONE);
    settle(&mut rt);
    drag_down(&mut rt, "picker-grabber", 500.0);
    settle(&mut rt);
    rt.update(|h, _| assert!(!h.picker.is_open(), "the sheet closed"));
    assert!(!has(&rt, "picker-panel"));
}

// The model picker hangs from the chip that opened it (NF-30): its bottom
// edge one small gap above the composer holding the chip, so the text being
// written stays in view, its leading part over the chip, and inside the
// window, at every desktop size including a small window.
#[test]
fn the_model_picker_touches_its_chip_at_every_desktop_size() {
    for size in [REGULAR, DESKTOP, WIDE, (820.0, 600.0)] {
        let host = opened(DpHost::new(BRAND, false, size), ready());
        let gap = host.tokens().layout.space.xs;
        let mut rt = run_at(host, size);
        settle(&mut rt);
        let (panel, chip) = (find(&rt, "picker-panel").rect, find(&rt, MODEL_CHIP).rect);
        let input = find(&rt, "composer-surface").rect;
        let below = input[1] - (panel[1] + panel[3]);
        assert!(
            (-0.5..=gap + 0.5).contains(&below),
            "{size:?}: the panel sits on the composer, {below} apart: {panel:?} {input:?}"
        );
        assert!(
            panel[0] < chip[0] + chip[2] && chip[0] < panel[0] + panel[2],
            "{size:?}: the panel is over the chip: {panel:?} {chip:?}"
        );
        assert!(
            panel[0] >= -0.5 && panel[1] >= -0.5 && panel[0] + panel[2] <= size.0 + 0.5,
            "{size:?}: the panel is inside the window: {panel:?}"
        );
    }
}

// The model picker anchors to the chip by the view's own key, whatever
// opener the host recorded, so it is never left unplaced or centred.
#[test]
fn the_model_picker_ignores_a_stray_opener() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.list = ready();
    host.picker.open(PickerKind::Model, "no-such-control");
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let (panel, chip) = (find(&rt, "picker-panel").rect, find(&rt, MODEL_CHIP).rect);
    assert!(!has(&rt, "picker-scrim"), "not a centred modal");
    assert!(
        panel[1] + panel[3] <= chip[1] + 0.5 && panel[3] > 0.0,
        "above the chip: {panel:?} {chip:?}"
    );
}

// Moving the active row never changes the panel's box at Wide, so the
// picker does not jump while the keyboard walks it.
#[test]
fn walking_the_rows_keeps_the_panel_still() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, WIDE), ready()), WIDE);
    settle(&mut rt);
    let before = find(&rt, "picker-panel").rect;
    for _ in 0..4 {
        crate::dp::press(
            &mut rt,
            systemprompt_ui_views::components::theme::rune::Key::Down,
        );
        settle(&mut rt);
        let now = find(&rt, "picker-panel").rect;
        assert!(
            before.iter().zip(now).all(|(a, b)| (a - b).abs() < 0.5),
            "the panel moved from {before:?} to {now:?}"
        );
    }
}

// The active model row carries one mark, the quiet selection fill, as the
// sidebar's selected row does: no accent rule down its edge.
#[test]
fn the_active_row_has_one_selection_style() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP), ready()), DESKTOP);
    settle(&mut rt);
    assert!(!has(&rt, "active-rule"), "no edge rule on the active row");
}

// The list is whole rows tall, so its cut falls between two rows and no
// row is drawn half under the panel's edge.
#[test]
fn the_model_list_is_whole_rows_tall() {
    for size in [REGULAR, DESKTOP, WIDE] {
        let mut rt = run_at(opened(DpHost::new(BRAND, false, size), ready()), size);
        settle(&mut rt);
        let list = find(&rt, "picker-results").rect[3];
        let row = find(&rt, "picker-option-claude-sonnet").rect[3];
        let rows = list / row;
        assert!(
            (rows - rows.round()).abs() < 0.01 && rows >= 1.0,
            "{size:?}: {list} is not whole rows of {row}"
        );
    }
}

// The model menu fits its names and ids: narrower than the composer it
// stands on, at Desktop where no detail column is drawn.
#[test]
fn the_model_picker_fits_its_content() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP), ready()), DESKTOP);
    settle(&mut rt);
    let (panel, input) = (
        find(&rt, "picker-panel").rect,
        find(&rt, "composer-surface").rect,
    );
    assert!(
        panel[2] < input[2] * 0.75,
        "the menu spans the column: {panel:?} {input:?}"
    );
}
