use systemprompt_harness::sync::HeartbeatState;
use systemprompt_harness_shared::Tone;
use systemprompt_harness_views::governance::heartbeat::{
    HeartbeatLine, Unsupported, heartbeat_line,
};
use systemprompt_models::bridge::instance::WindowStatus;

#[test]
fn heartbeat_states_map_to_lines() {
    assert_eq!(heartbeat_line(None, true), HeartbeatLine::Unavailable);
    assert_eq!(
        heartbeat_line(Some(&HeartbeatState::Online), true).tone(),
        Tone::Success
    );
    let old = HeartbeatState::Unsupported {
        min_bridge_version: "0.90.0".to_owned(),
        window: Some(WindowStatus::Below),
    };
    assert_eq!(
        heartbeat_line(Some(&old), true),
        HeartbeatLine::Unsupported {
            minimum: "0.90.0".to_owned(),
            reason: Unsupported::TooOld
        }
    );
    let refused = HeartbeatState::Unsupported {
        min_bridge_version: "1.0.0".to_owned(),
        window: None,
    };
    assert!(matches!(
        heartbeat_line(Some(&refused), true),
        HeartbeatLine::Unsupported {
            reason: Unsupported::Refused,
            ..
        }
    ));
}

#[test]
fn a_signed_in_device_waits_for_its_first_report_instead_of_reading_paused() {
    assert_eq!(
        heartbeat_line(Some(&HeartbeatState::Paused), true),
        HeartbeatLine::Waiting
    );
    assert_eq!(
        heartbeat_line(Some(&HeartbeatState::Paused), false),
        HeartbeatLine::Paused
    );
}

#[test]
fn nobody_signed_in_reads_paused_whatever_the_heartbeat_last_learned() {
    assert_eq!(
        heartbeat_line(Some(&HeartbeatState::Online), false),
        HeartbeatLine::Paused
    );
    assert_eq!(heartbeat_line(None, false), HeartbeatLine::Unavailable);
}
