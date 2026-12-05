//! The ledger keeps public keys, token hashes and the log across restarts;
//! the desktop key opens again with the sealer that sealed it.

use systemprompt::device::secure::MemorySealer;
use systemprompt::identifiers::AccountId;
use systemprompt::remote_protocol::keys::KeyPair;
use systemprompt::remote_protocol::pairing::PairingToken;
use systemprompt_device_members::remote::RemoteDeskError;
use systemprompt_device_members::remote::identity::desk_key;
use systemprompt_device_members::remote::ledger::{DeskAuditEvent, PhoneLedger};

const NOW: u64 = 1_800_000_000_000;

#[test]
fn phones_are_kept_per_account_and_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let (work, home) = (AccountId::new("work"), AccountId::new("home"));
    let phone = KeyPair::generate().unwrap().public;
    let ledger = PhoneLedger::open(dir.path()).unwrap();
    ledger.set_enabled(true).unwrap();
    ledger.add(&work, &phone, 7).unwrap();
    ledger.add(&work, &phone, 9).unwrap();
    assert!(ledger.rename(&work, &phone, "  Pixel  ").unwrap());
    assert!(!ledger.rename(&home, &phone, "Other").unwrap());

    let reopened = PhoneLedger::open(dir.path()).unwrap();
    assert!(reopened.enabled() && reopened.confirmed());
    assert!(reopened.knows(&work, &phone));
    assert!(!reopened.knows(&home, &phone));
    let kept = reopened.phones(&work);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name.as_deref(), Some("Pixel"));
    assert_eq!(kept[0].paired_at, 7);
    assert_eq!(kept[0].public_key(), Some(phone));

    assert!(reopened.remove(&work, &phone).unwrap().is_some());
    assert_eq!(reopened.phones(&work).len(), 0);
    reopened.set_enabled(false).unwrap();
    assert!(!reopened.enabled() && reopened.confirmed());
}

#[test]
fn a_pairing_token_is_single_use_until_its_pairing_expires() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = PhoneLedger::open(dir.path()).unwrap();
    let token = PairingToken::generate().unwrap();
    assert!(!ledger.used(&token, NOW));
    assert!(ledger.claim(&token, NOW + 1_000, NOW).unwrap());
    assert!(!ledger.claim(&token, NOW + 1_000, NOW).unwrap());
    assert!(PhoneLedger::open(dir.path()).unwrap().used(&token, NOW));
    assert!(!ledger.used(&token, NOW + 1_000));
    assert!(ledger.claim(&token, NOW + 5_000, NOW + 2_000).unwrap());
}

#[test]
fn the_log_counts_a_repeated_event_in_one_entry_and_keeps_fifty() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = PhoneLedger::open(dir.path()).unwrap();
    ledger
        .audit("Pixel".to_owned(), DeskAuditEvent::Connected, 1)
        .unwrap();
    ledger
        .audit("Pixel".to_owned(), DeskAuditEvent::Connected, 5)
        .unwrap();
    ledger
        .audit("Pixel".to_owned(), DeskAuditEvent::Disconnected, 6)
        .unwrap();
    let log = ledger.log();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].event, DeskAuditEvent::Disconnected);
    assert_eq!((log[1].count, log[1].since, log[1].at), (2, 1, 5));
    for at in 0..60 {
        let event = if at % 2 == 0 {
            DeskAuditEvent::Paired
        } else {
            DeskAuditEvent::Revoked
        };
        ledger.audit("Pixel".to_owned(), event, at).unwrap();
    }
    assert_eq!(ledger.log().len(), 50);
}

#[test]
fn the_desktop_key_opens_again_and_is_made_anew_when_lost() {
    let dir = tempfile::tempdir().unwrap();
    let sealer = MemorySealer::for_tests();
    let first = desk_key(dir.path(), &sealer).unwrap();
    assert_eq!(desk_key(dir.path(), &sealer).unwrap(), first);
    let stored = std::fs::read(dir.path().join("desk.key")).unwrap();
    assert_ne!(stored.as_slice(), first.secret.as_bytes().as_slice());

    let other = MemorySealer::for_tests();
    let renewed = desk_key(dir.path(), &other).unwrap();
    assert_ne!(renewed, first);

    let empty = tempfile::tempdir().unwrap();
    let refused = desk_key(empty.path(), &MemorySealer::disabled());
    assert!(matches!(refused, Err(RemoteDeskError::Insecure(_))));
}
