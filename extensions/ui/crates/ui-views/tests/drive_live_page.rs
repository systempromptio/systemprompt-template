// A live page: who published it and what it may call, the consent and the
// write approval it asks above its frame (once, always or deny), the slot
// the host's web pane fills, inert while a prompt shows, and the refused
// and unavailable states with their way forward.

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::drive::live_page::{
    LiveFrame, LiveIntent, LivePage, LivePrompt, LiveServer, LiveTool, live_frame_key, live_page,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::work_support::{BRAND, assert_labelled, click, find, has, run, tokens};

struct Host {
    page: LivePage,
    intents: Vec<LiveIntent>,
}

fn send(h: &mut Host, i: LiveIntent) {
    h.intents.push(i);
}

fn view(h: &Host, _: &mut Cx<Host>) -> El {
    live_page(tokens(BRAND, false), &h.page, (SizeClass::Regular, send))
}

fn page(locale: Locale, prompt: Option<LivePrompt>, frame: LiveFrame) -> Host {
    Host {
        page: LivePage {
            locale,
            document: DocumentId::new("doc-live"),
            name: "Pipeline".to_owned(),
            publisher: "Ana".to_owned(),
            servers: vec![LiveServer {
                id: McpServerId::new("crm"),
                name: "CRM".to_owned(),
                tools: vec![
                    LiveTool {
                        name: McpToolName::new("list_deals"),
                        writes: false,
                    },
                    LiveTool {
                        name: McpToolName::new("close_deal"),
                        writes: true,
                    },
                ],
            }],
            prompt,
            frame,
        },
        intents: Vec::new(),
    }
}

#[test]
fn the_policy_names_the_publisher_and_each_call() {
    let rt = run(
        page(Locale::En, None, LiveFrame::Shown { pane: 3 }),
        view,
        false,
    );
    assert_labelled(&rt);
    assert_eq!(
        find(&rt, "live-publisher").text.as_deref(),
        Some("Published by Ana")
    );
    assert_eq!(
        find(&rt, "live-call-crm-close_deal").label.as_deref(),
        Some("close_deal on CRM, may change data")
    );
    let slot = find(&rt, &live_frame_key(3));
    assert_eq!(slot.label.as_deref(), Some("Pipeline, live page"));
    assert!(slot.rect[3] > 0.0, "the slot has room for the web pane");
}

#[test]
fn consent_is_given_once_or_always_or_denied() {
    let consent = LivePrompt::Consent {
        servers: vec![McpServerId::new("crm")],
    };
    let mut rt = run(
        page(Locale::En, Some(consent), LiveFrame::Shown { pane: 1 }),
        view,
        false,
    );
    assert_eq!(
        find(&rt, "live-prompt").label.as_deref(),
        Some("Allow this page to use your connectors?")
    );
    assert_eq!(find(&rt, "live-prompt-line-1").text.as_deref(), Some("CRM"));
    for key in ["live-allow-once", "live-allow-always", "live-deny"] {
        click(&mut rt, key);
    }
    rt.update(|h, _| {
        assert_eq!(
            h.intents,
            [
                LiveIntent::AllowOnce,
                LiveIntent::AllowAlways,
                LiveIntent::Deny
            ]
        );
    });
}

#[test]
fn a_write_asks_with_its_summary() {
    let confirm = LivePrompt::Confirm {
        server: McpServerId::new("crm"),
        tool: McpToolName::new("close_deal"),
        summary: vec![("deal".to_owned(), "Acme".to_owned())],
        connector: true,
    };
    let rt = run(
        page(Locale::Nl, Some(confirm), LiveFrame::Shown { pane: 1 }),
        view,
        false,
    );
    assert_eq!(
        find(&rt, "live-prompt-line-0").text.as_deref(),
        Some("De pagina wil close_deal op CRM als jou uitvoeren. Ze kan daar gegevens wijzigen.")
    );
    assert_eq!(
        find(&rt, "live-prompt-line-2").text.as_deref(),
        Some("deal: Acme")
    );
}

#[test]
fn refused_and_unavailable_pages_say_so_and_draw_no_slot() {
    let refused = LiveFrame::Refused {
        reason: "Policy blocks crm".to_owned(),
    };
    let rt = run(page(Locale::En, None, refused), view, false);
    assert_eq!(
        find(&rt, "live-refused").label.as_deref(),
        Some("This live page is blocked")
    );
    assert!(!has(&rt, &live_frame_key(1)));
    let mut rt = run(page(Locale::Es, None, LiveFrame::Unavailable), view, false);
    assert!(has(&rt, "live-unavailable"));
    click(&mut rt, "action");
    rt.update(|h, _| assert_eq!(h.intents, [LiveIntent::Retry]));
}
