use systemprompt_device_members::routines::RoutinesExtension;
use systemprompt_harness::contract::{SpExtensionRegistration, SpExtensions};
use systemprompt_plans_runner::PlansExtension;

// Why: the desktop's WIRED list is the host's own (crate-private); the
// registration line is read from its source, the way the window links it.
const DESKTOP_SERVICES: &str = include_str!("../../../../hosts/desktop/src/live/services.rs");

#[test]
fn the_desktop_wires_the_plans_extension() {
    let wired = DESKTOP_SERVICES
        .split("const WIRED")
        .nth(1)
        .unwrap()
        .split("];")
        .next()
        .unwrap();
    assert!(
        wired.contains("SpExtensionRegistration::of::<systemprompt_plans_runner::PlansExtension>(")
    );
    assert!(wired.contains("systemprompt_plans_runner::PlansExtension::ID"));
    let count = wired.matches("SpExtensionRegistration::of::").count()
        + wired.matches("SpExtensionRegistration::core::").count();
    assert!(DESKTOP_SERVICES.contains(&format!("[SpExtensionRegistration; {count}]")));
}

#[test]
fn the_plans_extension_registers_beside_routines() {
    let registrations = [
        SpExtensionRegistration::of::<RoutinesExtension>(RoutinesExtension::ID),
        SpExtensionRegistration::of::<PlansExtension>(PlansExtension::ID),
    ];
    assert!(SpExtensions::from_registrations(&registrations).is_ok());
    assert_eq!(PlansExtension::ID.as_str(), "plans");
}
