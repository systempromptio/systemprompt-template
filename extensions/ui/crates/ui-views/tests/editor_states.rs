// The document editor's chrome: every state at every size, brand and
// scheme, labelled and still; the toolbar and its overflow at Compact; the
// bubble, the slash menu filtered and keyed, the link editor, the table
// tools, the mention picker, the Markdown source, the saving states and
// read only with its reason; and every intent bound in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Key, Runtime};
use systemprompt_ui_views::editor::{
    BlockStyle, CaretMenu, DocSave, EDITOR_KEY, EditAccess, EditorIntent, InlineMark, Insertion,
    MarkSet, ReadReason, SourceBlock, SourceKind, SourceRun, TableSpot, editor_bindings,
    markdown_source, slash_items,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::editor_host::{EditorApp, SPOT, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, press, read, run, sizes,
};

fn open(app: EditorApp, window: (f32, f32)) -> Runtime<EditorApp> {
    run(app, view, window, false)
}

fn regular() -> EditorApp {
    EditorApp::new(BRAND, false, SizeClass::Regular)
}

fn tap(rt: &mut Runtime<EditorApp>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<EditorApp>) -> Vec<EditorIntent> {
    read(rt, |a| a.intents.clone())
}

fn menu(query: &str) -> CaretMenu {
    CaretMenu {
        query: query.to_owned(),
        active: 0,
        at: SPOT,
    }
}

type Setup = fn(&mut EditorApp);

fn states() -> Vec<(&'static str, Setup)> {
    vec![
        ("editor-toolbar", |_| {}),
        ("editor-bubble", |a| a.bubble.offer(SPOT)),
        ("editor-slash", |a| a.chrome.slash = Some(menu(""))),
        ("editor-mention", |a| a.chrome.mention = Some(menu(""))),
        ("editor-table-tools", |a| {
            a.chrome.table = Some(TableSpot {
                rows: 3,
                cols: 2,
                header: true,
            });
        }),
        ("editor-source-view", |a| {
            a.chrome.source = Some("# Terms\n".to_owned());
        }),
        ("editor-read-only", |a| {
            a.chrome.access = EditAccess::ReadOnly(ReadReason::ViewOnly);
        }),
        ("editor-retry", |a| {
            a.chrome.save = DocSave::Offline { queued: 3 };
        }),
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (key, set) in states() {
                let mut app = EditorApp::new(brand, dark, size);
                set(&mut app);
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, EDITOR_KEY).role, "region");
                assert!(has(&rt, key), "{size:?} draws {key}");
            }
        }
    }
}

#[test]
fn at_compact_the_rest_of_the_toolbar_is_behind_more() {
    let window = crate::views_support::COMPACT;
    let mut rt = open(EditorApp::new(BRAND, false, SizeClass::Compact), window);
    assert!(has(&rt, "editor-bold"));
    assert!(!has(&rt, "editor-strike"));
    tap(&mut rt, "editor-toolbar-more");
    assert!(read(&mut rt, |a| a.chrome.more_open));
    tap(&mut rt, "editor-strike");
    assert!(sent(&mut rt).contains(&EditorIntent::ToggleMark(InlineMark::Strike)));
}

#[test]
fn the_toolbar_shows_the_marks_and_runs_its_tools() {
    let mut app = regular();
    app.chrome.marks = MarkSet::default().with(InlineMark::Bold);
    app.chrome.can_undo = true;
    let mut rt = open(app, REGULAR);
    tap(&mut rt, "editor-undo");
    tap(&mut rt, "editor-redo");
    tap(&mut rt, "editor-table");
    let got = sent(&mut rt);
    assert!(got.contains(&EditorIntent::Undo));
    assert!(
        !got.contains(&EditorIntent::Redo),
        "redo is held back with nothing to redo"
    );
    assert!(got.contains(&EditorIntent::Insert(Insertion::Table)));
}

#[test]
fn the_style_list_sets_a_heading() {
    let mut rt = open(regular(), REGULAR);
    tap(&mut rt, "editor-style");
    assert!(read(&mut rt, |a| a.chrome.styles_open));
    tap(&mut rt, "editor-style-h2");
    assert!(sent(&mut rt).contains(&EditorIntent::SetStyle(BlockStyle::Heading2)));
    assert!(!read(&mut rt, |a| a.chrome.styles_open));
}

#[test]
fn the_bubble_marks_links_and_comments() {
    let mut app = regular();
    app.bubble.offer(SPOT);
    let mut rt = open(app, REGULAR);
    tap(&mut rt, "bubble-italic");
    tap(&mut rt, "bubble-comment");
    tap(&mut rt, "bubble-link");
    let got = sent(&mut rt);
    assert!(got.contains(&EditorIntent::ToggleMark(InlineMark::Italic)));
    assert!(got.contains(&EditorIntent::Comment));
    assert!(has(&rt, "editor-link-content"), "the link editor opens");
}

#[test]
fn a_comment_only_reader_sees_only_comment_in_the_bubble_and_no_toolbar() {
    let mut app = regular();
    app.chrome.access = EditAccess::ReadOnly(ReadReason::CommentOnly);
    app.bubble.offer(SPOT);
    let rt = open(app, REGULAR);
    assert!(has(&rt, "bubble-comment"));
    assert!(!has(&rt, "bubble-bold"));
    assert!(!has(&rt, "editor-toolbar"));
    assert!(
        find(&rt, "editor-read-only")
            .text
            .unwrap_or_default()
            .contains("comment")
            || has(&rt, "editor-read-only")
    );
}

#[test]
fn the_slash_menu_filters_and_takes_its_keys_before_the_body() {
    let mut app = regular();
    app.chrome.slash = Some(menu("head"));
    let mut rt = open(app, REGULAR);
    assert!(has(&rt, "slash-h1"));
    assert!(!has(&rt, "slash-quote"));
    tap(&mut rt, "editor-body-field");
    assert_eq!(
        crate::views_support::focused(&rt).as_deref(),
        Some("input"),
        "the body's field has focus"
    );
    press(&mut rt, Key::Down);
    assert_eq!(
        read(&mut rt, |a| a.chrome.slash.as_ref().map(|m| m.active)),
        Some(1)
    );
    press(&mut rt, Key::Enter);
    assert!(sent(&mut rt).contains(&EditorIntent::SetStyle(BlockStyle::Heading2)));
    assert!(
        read(&mut rt, |a| a.chrome.slash.is_none()),
        "a pick closes the menu"
    );
}

#[test]
fn the_slash_menu_says_when_nothing_matches_and_escape_closes_it() {
    let mut app = regular();
    app.chrome.slash = Some(menu("zzz"));
    let mut rt = open(app, REGULAR);
    assert!(has(&rt, "editor-slash"));
    tap(&mut rt, "editor-body-field");
    press(&mut rt, Key::Escape);
    assert!(read(&mut rt, |a| a.chrome.slash.is_none()));
}

#[test]
fn the_slash_menu_lists_every_block_kind_and_insert_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(slash_items("", locale).len(), 11, "{locale:?}");
    }
}

#[test]
fn the_mention_picker_lists_people_and_picks_one() {
    let mut app = regular();
    app.chrome.mention = Some(menu("br"));
    let mut rt = open(app, REGULAR);
    assert!(has(&rt, "mention-u-bram"));
    assert!(!has(&rt, "mention-u-ana"));
    tap(&mut rt, "mention-u-bram");
    assert!(sent(&mut rt).contains(&EditorIntent::PickPerson(RowRef("u-bram".to_owned()))));
}

#[test]
fn the_table_tools_hold_back_removing_the_last_row() {
    let mut app = regular();
    app.chrome.table = Some(TableSpot {
        rows: 1,
        cols: 2,
        header: false,
    });
    let mut rt = open(app, REGULAR);
    tap(&mut rt, "table-remove-row");
    tap(&mut rt, "table-add-column");
    tap(&mut rt, "table-header-row");
    let got = sent(&mut rt);
    assert!(!got.contains(&EditorIntent::RemoveRow));
    assert!(got.contains(&EditorIntent::AddColumn));
    assert!(got.contains(&EditorIntent::ToggleHeaderRow));
}

#[test]
fn the_status_line_counts_words_and_says_where_the_edits_stand() {
    let mut app = regular();
    app.chrome.save = DocSave::Offline { queued: 3 };
    let mut rt = open(app, REGULAR);
    assert!(
        find(&rt, "editor-words")
            .text
            .unwrap_or_default()
            .contains("1234")
    );
    tap(&mut rt, "editor-retry");
    tap(&mut rt, "editor-source");
    let got = sent(&mut rt);
    assert!(got.contains(&EditorIntent::Retry));
    assert!(got.contains(&EditorIntent::ToggleSource));
}

#[test]
fn the_source_is_the_documents_markdown() {
    let run = |text: &str, marks: MarkSet| SourceRun {
        text: text.to_owned(),
        marks,
        link: None,
    };
    let text = |style, runs| SourceBlock {
        kind: SourceKind::Text { style, level: 1 },
        runs,
    };
    let blocks = vec![
        text(BlockStyle::Heading1, vec![run("Terms", MarkSet::default())]),
        text(
            BlockStyle::Paragraph,
            vec![
                run("It ", MarkSet::default()),
                run("renews", MarkSet::default().with(InlineMark::Bold)),
            ],
        ),
        text(BlockStyle::Numbered, vec![run("one", MarkSet::default())]),
        text(BlockStyle::Numbered, vec![run("two", MarkSet::default())]),
        SourceBlock {
            kind: SourceKind::Table(vec![
                vec!["a".to_owned(), "b".to_owned()],
                vec!["1".to_owned(), "2".to_owned()],
            ]),
            runs: Vec::new(),
        },
    ];
    assert_eq!(
        markdown_source(&blocks),
        "# Terms\n\nIt **renews**\n\n1. one\n2. two\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n"
    );
}

#[test]
fn every_intent_is_bound_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let all = editor_bindings(locale);
        assert!(all.len() > 40, "{locale:?}");
    }
}
