use std::path::PathBuf;

use systemprompt_harness_brand::{Brand, Channel, Identity, identity};

#[test]
fn internal_has_no_channel_label() {
    for brand in Brand::ALL {
        assert_eq!(
            Identity::of(brand, Channel::Internal).channel().label(),
            None
        );
        assert_eq!(
            Identity::of(brand, Channel::Canary).channel().label(),
            Some("Canary")
        );
        assert_eq!(
            Identity::of(brand, Channel::Dev).channel().label(),
            Some("Dev")
        );
    }
}

#[test]
fn brand_tables_hold_the_agreed_values() {
    let sp = Identity::of(Brand::Systemprompt, Channel::Internal);
    assert_eq!(sp.display_name(), "systemprompt Harness");
    assert_eq!(sp.vendor(), "systemprompt");
    assert_eq!(sp.scheme(), "sp-harness");
    assert_eq!(sp.app_id(), "io.systemprompt.harness");
}

#[test]
fn only_a_dev_build_names_a_default_instance() {
    let dev = option_env!("SYSTEMPROMPT_HARNESS_DEV_INSTANCE").unwrap_or("http://localhost:8080");
    for brand in Brand::ALL {
        assert_eq!(brand.default_instance(), None);
        assert_eq!(
            Identity::of(brand, Channel::Internal).default_instance(),
            None
        );
        assert_eq!(
            Identity::of(brand, Channel::Canary).default_instance(),
            None
        );
        assert_eq!(
            Identity::of(brand, Channel::Dev).default_instance(),
            Some(dev)
        );
    }
}

#[test]
fn data_root_is_vendor_then_display_name() {
    let id = Identity::of(Brand::Systemprompt, Channel::Canary);
    let root = id.data_root();
    assert!(root.ends_with(PathBuf::from("systemprompt").join("systemprompt Harness Canary")));
}

#[test]
fn device_label_names_the_build_and_host() {
    let id = Identity::of(Brand::Systemprompt, Channel::Dev);
    assert_eq!(
        id.device_label("WS-042"),
        "systemprompt Harness Dev on WS-042"
    );
}

#[test]
fn current_identity_is_in_the_table() {
    let id = identity();
    assert_eq!(id, Identity::of(Brand::CURRENT, Channel::CURRENT));
    let workspace = include_str!("../../../Cargo.toml");
    assert!(
        workspace
            .lines()
            .any(|line| line.trim() == format!("version = \"{}\"", id.version())),
        "the identity's version is the brand workspace's version"
    );
    assert_eq!(id.config_dir_name(), ".harness");
}
