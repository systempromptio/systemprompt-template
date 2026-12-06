//! The Remote control page reaches the connection log: the handle's audit
//! is read into the page's model, a flood is one line, and Show more opens
//! the rest.

use serde_json::{Value, json};
use systemprompt_ui_views::remote::{LOG_LENGTH, LogEvent, RemoteIntent, shown_lines};

use systemprompt_device_members::remote::RemoteDeskView;

use super::super::tests::signed_in;
use super::{RemoteEvent, intent, on_event, page_model};

// JSON: the fixture writes the handle's view in its JSON wire form.
fn desk(over: &Value) -> RemoteDeskView {
    let mut base = json!({
        "enabled": true, "confirmed": true, "status": "connected", "failure": null,
        "instance": "https://acme.example", "fingerprint": "11:22", "pairing": null,
        "phones": [], "audit": []
    });
    if let (Some(base), Some(over)) = (base.as_object_mut(), over.as_object()) {
        base.extend(over.clone());
    }
    serde_json::from_value(base).unwrap_or_else(|e| panic!("{e}"))
}

// JSON: the fixture writes the handle's view in its JSON wire form.
fn audit(n: usize) -> Value {
    let entries: Vec<Value> = (0..n)
        .map(|i| {
            let event = if i % 2 == 0 {
                "connected"
            } else {
                "disconnected"
            };
            json!({"at": 1000 * i, "count": 1, "since": 1000 * i, "phone": "Pixel", "event": event})
        })
        .collect();
    json!({ "audit": entries })
}

#[test]
fn the_page_reads_the_log_and_a_flood_is_one_line() {
    let mut app = signed_in();
    let flood = json!({"audit": [
        {"at": 9000, "count": 143, "since": 1000, "phone": "Pixel", "event": "connected"}
    ]});
    on_event(&mut app, RemoteEvent::View(Box::new(desk(&flood))));
    let model = page_model(&app);
    assert_eq!(model.log.len(), 1);
    assert_eq!(model.log[0].event, LogEvent::Connected);
    let (lines, more) = shown_lines(&model);
    assert_eq!((lines.len(), lines[0].count, more), (1, 143, false));
}

#[test]
fn show_more_opens_the_whole_log() {
    let mut app = signed_in();
    on_event(&mut app, RemoteEvent::View(Box::new(desk(&audit(30)))));
    let (lines, more) = shown_lines(&page_model(&app));
    assert_eq!((lines.len(), more), (LOG_LENGTH, true));
    intent(&mut app, RemoteIntent::ShowMoreLog);
    let (lines, more) = shown_lines(&page_model(&app));
    assert_eq!((lines.len(), more), (30, false));
}
