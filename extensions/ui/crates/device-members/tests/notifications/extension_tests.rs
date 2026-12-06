use std::sync::Arc;

use systemprompt::harness::contract::SpExtension;
use systemprompt::harness::extension::ExtensionId;
use systemprompt_device_members::notifications::{
    FeedStatus, NotificationsExtension, NotificationsHandle,
};

use crate::assembly::{assemble, member};
use crate::notifications::support::{applied, context, enabled};

const INSTANCE: &str = "https://sp.example.com";

#[test]
fn the_extension_is_named_notifications_and_optional() {
    let metadata = NotificationsExtension::default().metadata();
    assert_eq!(metadata.id.as_str(), "notifications");
    assert!(!metadata.required);
    assert_eq!(metadata.dependencies, Vec::<ExtensionId>::new());
}

#[tokio::test]
async fn the_handle_follows_only_an_instance_that_enables_it() {
    let root = tempfile::tempdir().unwrap();
    let ctx = context(root.path());
    let extension = Arc::new(NotificationsExtension::default());
    let assembled = assemble(&ctx, [member(&extension)]);
    let handle = assembled.provided::<NotificationsHandle>();
    assert_eq!(handle.status(), FeedStatus::Withheld);
    let appliers = assembled.appliers();

    appliers
        .apply(&applied(INSTANCE, Some(enabled(&["notifications"]))))
        .unwrap();
    assert_eq!(handle.status(), FeedStatus::Connecting);

    appliers
        .apply(&applied(INSTANCE, Some(enabled(&["drive"]))))
        .unwrap();
    assert_eq!(handle.status(), FeedStatus::Withheld);

    appliers
        .apply(&applied(INSTANCE, Some(enabled(&["notifications"]))))
        .unwrap();
    appliers.apply(&applied(INSTANCE, None)).unwrap();
    assert_eq!(handle.status(), FeedStatus::Withheld);

    appliers
        .apply(&applied(INSTANCE, Some(enabled(&["notifications"]))))
        .unwrap();
    appliers.clear();
    assert_eq!(handle.status(), FeedStatus::Withheld);
}

#[tokio::test]
async fn the_extension_contributes_the_feed_service() {
    let root = tempfile::tempdir().unwrap();
    let ctx = context(root.path());
    let extension = Arc::new(NotificationsExtension::default());
    let services = assemble(&ctx, [member(&extension)]).services();
    assert_eq!(services.len(), 1);
    assert_eq!(
        services.iter().next().unwrap().item.name(),
        "notifications-feed"
    );
}
