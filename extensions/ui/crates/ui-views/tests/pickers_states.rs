// The pickers in every state, in both brands and schemes at Compact,
// Regular and Wide: ready with the recent first, filtered with the matched
// characters kept, loading in the list's own geometry, an empty list, an
// empty search, failed, offline and refused by policy, and the detail
// column at Wide only.

use systemprompt_ui_views::pickers::{
    PickerItem, PickerKind, PickerList, Ranked, model_items, ranked,
};

use crate::dp::{
    BRAND, DESKTOP, DpHost, MODEL_CHIP, PHONE, REGULAR, WIDE, assert_labelled, assert_still,
    assert_touch, find, has, matrix, models, run_at, settle,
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
        if size == PHONE {
            assert!(row.rect[3] >= 43.5, "touch rows at Compact");
            assert_touch(&rt, "picker-panel");
            assert!(panel.rect[2] > 300.0, "the panel spans the phone");
        } else {
            assert!(has(&rt, "picker-footer"));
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
