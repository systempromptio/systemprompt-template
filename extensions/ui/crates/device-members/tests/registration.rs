use systemprompt_device_members::members;

#[test]
fn members_register_in_composition_order() {
    let ids: Vec<String> = members()
        .iter()
        .map(|registration| registration.id.as_str().to_owned())
        .collect();
    assert_eq!(
        ids,
        [
            "drive",
            "brain",
            "notifications",
            "slack",
            "work",
            "routines",
            "remote"
        ]
    );
}
