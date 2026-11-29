//! What a start the single instance refused prints, logs and exits with.

use std::io;
use std::path::PathBuf;

use systemprompt_harness_shell::app::single_instance::{self, InstanceError, REFUSED_STATUS};

#[test]
fn a_socket_path_too_long_names_the_path_the_limit_and_the_remedy() {
    let path = PathBuf::from("/very/long/data/root/instance.sock");
    let refusal = single_instance::refusal(&InstanceError::EndpointTooLong {
        path: path.clone(),
        limit: 108,
    });
    assert!(refusal.message.contains(&path.display().to_string()));
    assert!(refusal.message.contains("108 bytes"));
    assert!(refusal.message.contains("shorter path"));
    assert_eq!(refusal.status, REFUSED_STATUS);
}

#[test]
fn a_lock_that_cannot_be_opened_names_the_operation_and_the_path() {
    let refusal = single_instance::refusal(&InstanceError::Io {
        op: "open",
        path: PathBuf::from("/data/instance.lock"),
        source: io::Error::from(io::ErrorKind::PermissionDenied),
    });
    assert!(
        refusal
            .message
            .starts_with("the app could not start: open /data/instance.lock")
    );
    assert_eq!(refusal.status, REFUSED_STATUS);
}

#[test]
fn a_running_app_that_does_not_answer_refuses_the_start() {
    let refusal = single_instance::refusal(&InstanceError::Unreachable {
        endpoint: PathBuf::from("/data/instance.sock"),
        source: io::Error::from(io::ErrorKind::ConnectionRefused),
    });
    assert!(
        refusal
            .message
            .starts_with("the running app did not take this start")
    );
    assert!(refusal.message.contains("/data/instance.sock"));
    assert_ne!(refusal.status, 0);
}
