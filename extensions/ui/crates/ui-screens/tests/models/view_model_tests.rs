//! The models the views read beside the session: modes, suggestions, file
//! search, history and pickers.

use systemprompt_models::session::transcript::HistoryWindow;
use systemprompt_models::sessions::{ExecutionMode, ModeAvailability, ModeOffer, ModeUnavailable};
use systemprompt_screens::file_search::{FileMatch, FileResults, FileSearch};
use systemprompt_screens::modes::ModePicker;
use systemprompt_screens::pickers::{PickerEntry, PickerList};
use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_screens::suggestions::{
    Suggestion, SuggestionAction, SuggestionSource, Suggestions,
};

const SANDBOX_MISSING: ModeAvailability = ModeAvailability::Unavailable {
    reason: ModeUnavailable::NoSandboxBackend,
};

fn offer(mode: ExecutionMode, availability: ModeAvailability) -> ModeOffer {
    ModeOffer { mode, availability }
}

#[test]
fn a_mode_picker_names_why_a_mode_cannot_start() {
    let picker = ModePicker::new(
        &[
            offer(ExecutionMode::Unrestricted, ModeAvailability::Available),
            offer(ExecutionMode::Sandboxed, SANDBOX_MISSING),
        ],
        Some(ExecutionMode::Unrestricted),
    );
    let sandboxed = picker.choice(ExecutionMode::Sandboxed).unwrap();
    assert_eq!(
        sandboxed.unavailable(),
        Some(ModeUnavailable::NoSandboxBackend)
    );
    assert!(!sandboxed.current);
    assert!(picker.choice(ExecutionMode::Unrestricted).unwrap().current);
    assert_eq!(picker.screen_state(), ScreenState::Partial);
    assert_eq!(ModePicker::Loading.screen_state(), ScreenState::Loading);
    let shut = ModePicker::new(&[offer(ExecutionMode::Sandboxed, SANDBOX_MISSING)], None);
    assert_eq!(shut.screen_state(), ScreenState::Denied);
}

#[test]
fn suggestions_load_then_list_or_empty() {
    let one = Suggestion {
        source: SuggestionSource::Project,
        label: "Run the tests".to_owned(),
        action: SuggestionAction::Prompt("run the tests".to_owned()),
    };
    assert_eq!(Suggestions::Loading.screen_state(), ScreenState::Loading);
    assert_eq!(
        Suggestions::Ready(Vec::new()).screen_state(),
        ScreenState::Empty
    );
    assert_eq!(
        Suggestions::Ready(vec![one]).screen_state(),
        ScreenState::Ready
    );
}

#[test]
fn a_cut_file_search_is_partial() {
    let found = FileMatch {
        path: "src/lib.rs".to_owned(),
        directory: false,
        matched: vec![0..1, 4..7],
    };
    let results = |truncated| FileResults {
        query: "lib".to_owned(),
        matches: vec![found.clone()],
        truncated,
    };
    assert_eq!(
        FileSearch::Searching {
            query: "lib".to_owned()
        }
        .screen_state(),
        ScreenState::Loading
    );
    assert_eq!(
        FileSearch::Done(FileResults::default()).screen_state(),
        ScreenState::Empty
    );
    assert_eq!(
        FileSearch::Done(results(true)).screen_state(),
        ScreenState::Partial
    );
    assert_eq!(
        FileSearch::Done(results(false)).screen_state(),
        ScreenState::Ready
    );
}

#[test]
fn earlier_history_makes_the_transcript_partial() {
    let window = |shown, earlier, loading_earlier| HistoryWindow {
        shown,
        earlier,
        loading_earlier,
    };
    assert_eq!(window(0, 0, true).screen_state(), ScreenState::Loading);
    assert_eq!(window(0, 0, false).screen_state(), ScreenState::Empty);
    assert_eq!(window(20, 31, false).screen_state(), ScreenState::Partial);
    assert_eq!(window(20, 0, false).screen_state(), ScreenState::Ready);
}

fn entry(key: u8, label: &str, recent: Option<usize>) -> PickerEntry<u8> {
    PickerEntry {
        key,
        label: label.to_owned(),
        group: None,
        recent,
        current: false,
        enabled: true,
    }
}

#[test]
fn a_picker_filters_by_label_and_puts_recent_first() {
    let entries = vec![
        entry(1, "Alpha", None),
        entry(2, "Beta", Some(0)),
        entry(3, "alps", None),
    ];
    let PickerList::Entries(all) = PickerList::filtered(entries.clone(), "") else {
        panic!("expected entries");
    };
    assert_eq!(all.iter().map(|e| e.key).collect::<Vec<_>>(), [2, 1, 3]);
    let PickerList::Entries(hits) = PickerList::filtered(entries.clone(), "AL") else {
        panic!("expected entries");
    };
    assert_eq!(hits.iter().map(|e| e.key).collect::<Vec<_>>(), [1, 3]);
    let none = PickerList::filtered(entries, "zeta");
    assert_eq!(none, PickerList::NoMatches);
    assert_eq!(none.screen_state(), ScreenState::Empty);
    assert_eq!(
        PickerList::<u8>::Loading.screen_state(),
        ScreenState::Loading
    );
}
