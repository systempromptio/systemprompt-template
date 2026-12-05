// The shelf of versions this run has seen, and the versions panel's moves.

use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactIntent, ArtifactRequest, BodyKind, EditOp, Shelf, answer, dispatch,
};

use super::{holding, id, list, text};

#[test]
fn the_shelf_keeps_one_entry_per_version_up_to_its_cap() {
    let mut shelf = Shelf::default();
    assert!(shelf.is_empty());
    for version in (1..=20).rev() {
        shelf.keep(version, format!("v{version}"), text("x"));
    }
    shelf.keep(20, "again".into(), text("y"));
    assert_eq!(shelf.len(), Shelf::CAP);
    assert!(shelf.get(8).is_none());
    assert_eq!(shelf.get(20).map(|held| held.title.as_str()), Some("again"));
    assert_eq!(shelf.versions().next(), Some(9));
}

#[test]
fn refs_run_newest_first_marking_unheld_and_current() {
    let mut shelf = Shelf::default();
    shelf.keep(2, "Two".into(), text("a"));
    shelf.keep(4, "Four".into(), list(false));
    let refs = shelf.refs(4);
    let versions: Vec<u32> = refs.iter().map(|r| r.version).collect();
    assert_eq!(versions, [4, 3, 2, 1]);
    assert!(refs[0].held && refs[0].current && refs[0].kind == BodyKind::List);
    assert!(!refs[1].held && !refs[1].current);
    assert!(refs[2].held && !refs[3].held);
}

#[test]
fn every_held_version_lands_on_the_shelf() {
    let mut fake = holding("t", text("one"));
    answer(
        &mut fake,
        ArtifactAnswer::Changed {
            id: id("t"),
            title: "t".into(),
            version: 2,
            body: text("two"),
        },
    );
    let shelf = &fake.state.get(&id("t")).map(|a| a.look.shelf.clone());
    assert_eq!(shelf.as_ref().map(Shelf::len), Some(2));
}

#[test]
fn versions_open_close_and_preview_only_a_held_version() {
    let mut fake = holding("t", text("one"));
    dispatch(&mut fake, ArtifactIntent::OpenVersions(id("t")));
    assert!(
        fake.state
            .get(&id("t"))
            .is_some_and(|a| a.look.versions_open)
    );
    let preview = |version| ArtifactIntent::PreviewVersion {
        id: id("t"),
        version,
    };
    dispatch(&mut fake, preview(Some(1)));
    assert_eq!(
        fake.state.get(&id("t")).and_then(|a| a.look.preview),
        Some(1)
    );
    dispatch(&mut fake, preview(Some(7)));
    assert_eq!(fake.state.get(&id("t")).and_then(|a| a.look.preview), None);
    dispatch(&mut fake, preview(Some(1)));
    dispatch(&mut fake, preview(None));
    assert_eq!(fake.state.get(&id("t")).and_then(|a| a.look.preview), None);
    dispatch(&mut fake, ArtifactIntent::CloseVersions(id("t")));
    assert!(
        fake.state
            .get(&id("t"))
            .is_some_and(|a| !a.look.versions_open)
    );
    assert_eq!(fake.asked.len(), 0);
}

#[test]
fn restore_writes_the_shelved_body_and_title() {
    let mut fake = holding("t", text("one"));
    answer(
        &mut fake,
        ArtifactAnswer::Changed {
            id: id("t"),
            title: "Later".into(),
            version: 2,
            body: text("two"),
        },
    );
    let op = EditOp::Restore { version: 1 };
    dispatch(&mut fake, ArtifactIntent::Edit { id: id("t"), op });
    assert_eq!(
        fake.asked.last(),
        Some(&ArtifactRequest::Write {
            id: id("t"),
            base_version: 2,
            title: Some("t".into()),
            body: text("one"),
        })
    );
}
