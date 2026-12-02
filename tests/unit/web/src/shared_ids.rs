//! The `GroupId` / `ProjectId` newtypes are transparent wrappers: every
//! access path (`as_str`, `into_inner`, `Display`) must
//! yield the same string that went in, so wrapping a value never changes what
//! a query or a template sees.

use systemprompt_web_admin::ids::{GroupId, ProjectId};

#[test]
fn group_id_round_trips_through_every_accessor() {
    let id = GroupId::new("europe-devs");
    assert_eq!(id.as_str(), "europe-devs");
    assert_eq!(id.to_string(), "europe-devs");
    assert_eq!(AsRef::<str>::as_ref(&id), "europe-devs");
    assert_eq!(id, "europe-devs");
    assert_eq!(id.into_inner(), "europe-devs");
}

#[test]
fn project_id_serialises_as_a_bare_string() {
    let id = ProjectId::new("core");
    assert_eq!(serde_json::to_string(&id).unwrap(), "\"core\"");
    let back: ProjectId = serde_json::from_str("\"core\"").unwrap();
    assert_eq!(back, id);
}

#[test]
fn empty_ids_are_carried_verbatim() {
    // The newtypes do not validate; an empty id stays empty rather than
    // becoming a placeholder.
    assert_eq!(GroupId::new("").as_str(), "");
    assert_eq!(ProjectId::new(String::new()).to_string(), "");
}
