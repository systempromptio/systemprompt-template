//! The gallery's design rules over an inline block.
//!
//! The window is the surface so the block draws no edge (N5), nothing loops
//! with no run in flight, a block still being read included (N1), and at
//! Compact every control in each edit state is a touch target (N9).

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_sections::artifact::{ArtifactBody, ArtifactListItem, EditTarget};
use systemprompt_ui_tour::probe::{assert_touch, find};

use super::fixture_tests::{InlineFixture, SIZES, app, block_view, id, run, table};
use super::keys::block_key;

fn list() -> ArtifactBody {
    let item = |title: &str, done| ArtifactListItem {
        title: title.to_owned(),
        note: None,
        done: Some(done),
    };
    ArtifactBody::List {
        items: vec![item("Draft", true), item("Review", false)],
    }
}

fn text() -> ArtifactBody {
    ArtifactBody::Text {
        markdown: "## Notes\n\nThe beta opens on Monday.".to_owned(),
    }
}

fn opened(body: ArtifactBody, f: impl FnOnce(&mut InlineFixture)) -> InlineFixture {
    let mut fixture = app(SizeClass::Compact, Some(body));
    if let Some(art) = fixture.state.items.get_mut(&id()) {
        art.look.expanded = true;
    }
    f(&mut fixture);
    fixture
}

fn look(
    fixture: &mut InlineFixture,
    f: impl FnOnce(&mut systemprompt_ui_sections::artifact::ArtifactLook),
) {
    if let Some(art) = fixture.state.items.get_mut(&id()) {
        f(&mut art.look);
    }
}

#[test]
fn the_block_draws_no_edge_on_the_window_ground() {
    for size in SIZES {
        for body in [Some(table()), None] {
            let rt = run(app(size, body), block_view);
            let block = find(&rt, &block_key("art_1"));
            assert!(
                block.border_color.is_none(),
                "{size:?}: the block draws an edge"
            );
        }
    }
}

#[test]
fn nothing_loops_with_no_run_in_flight() {
    for size in SIZES {
        for body in [Some(table()), Some(list()), None] {
            let rt = run(app(size, body), block_view);
            let looping: Vec<String> = rt
                .elements()
                .into_iter()
                .filter(|e| !e.exiting && e.loop_phase.is_some())
                .map(|e| e.path)
                .collect();
            assert!(looping.is_empty(), "{size:?}: {looping:?} loops");
        }
    }
}

#[test]
fn every_control_is_a_touch_target_at_compact() {
    let states = [
        opened(table(), |_| {}),
        opened(list(), |_| {}),
        opened(list(), |f| {
            look(f, |l| l.edit.open = Some(EditTarget::Item { index: 1 }));
        }),
        opened(table(), |f| {
            look(f, |l| l.edit.open = Some(EditTarget::Row { row: 0 }));
        }),
        opened(text(), |f| {
            look(f, |l| l.edit.open = Some(EditTarget::Markdown));
        }),
        opened(text(), |f| look(f, |l| l.versions_open = true)),
    ];
    for fixture in states {
        let rt = run(fixture, block_view);
        assert_touch(&rt);
    }
}
