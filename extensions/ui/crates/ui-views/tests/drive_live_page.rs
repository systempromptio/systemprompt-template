// A live page: who published it and what it may call, the consent and the
// write approval it asks above its frame (once, always or deny), the slot
// the host's web pane fills, inert while a prompt shows, and the refused
// and unavailable states with their way forward; the permissions panel
// with Forget, the status line, and the slot's place handed to the host.

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::drive::live_page::{
    LiveFrame, LiveGrant, LiveIntent, LivePage, LivePrompt, LiveReport, LiveServer, LiveStatus,
    LiveTool, forget_key, grant_key, live_bindings, live_frame_key, live_page,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::work_support::{BRAND, assert_labelled, click, find, has, run, tokens};

struct Host {
    page: LivePage,
    intents: Vec<LiveIntent>,
    placed: Vec<LiveReport>,
}

fn send(h: &mut Host, i: LiveIntent) {
    h.intents.push(i);
}

fn report(h: &mut Host, r: LiveReport) {
    h.placed.push(r);
}

fn view(h: &Host, _: &mut Cx<Host>) -> El {
    live_page(
        tokens(BRAND, false),
        &h.page,
        (SizeClass::Regular, send, report),
    )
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
                grant: LiveGrant::Granted,
            }],
            prompt,
            status: LiveStatus {
                calls_left: 48,
                limit: 50,
                reading: None,
                withheld: false,
            },
            frame,
        },
        intents: Vec::new(),
        placed: Vec::new(),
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

#[test]
fn the_permissions_panel_names_each_grant_and_forgets_it() {
    let mut rt = run(
        page(Locale::En, None, LiveFrame::Shown { pane: 2 }),
        view,
        false,
    );
    assert_eq!(
        find(&rt, &grant_key(0)).label.as_deref(),
        Some("CRM: allowed")
    );
    click(&mut rt, &forget_key(0));
    rt.update(|h, _| assert_eq!(h.intents, [LiveIntent::Revoke(0)]));
}

#[test]
fn forget_stays_drawn_but_inert_where_nothing_is_decided() {
    let mut host = page(Locale::Fr, None, LiveFrame::Shown { pane: 2 });
    host.page.servers[0].grant = LiveGrant::AskFirst;
    let mut rt = run(host, view, false);
    assert_eq!(
        find(&rt, &grant_key(0)).label.as_deref(),
        Some("CRM : demande d'abord")
    );
    assert!(has(&rt, &forget_key(0)));
    click(&mut rt, &forget_key(0));
    rt.update(|h, _| assert_eq!(h.intents.len(), 0));
}

#[test]
fn the_status_line_says_calls_left_the_heading_and_what_is_withheld() {
    let mut host = page(Locale::En, None, LiveFrame::Shown { pane: 2 });
    host.page.status.reading = Some("Pipeline".to_owned());
    host.page.status.withheld = true;
    let rt = run(host, view, false);
    assert_eq!(
        find(&rt, "live-status-calls").text.as_deref(),
        Some("48 of 50 calls left")
    );
    assert_eq!(
        find(&rt, "live-status-reading").text.as_deref(),
        Some("Reading: Pipeline")
    );
    assert!(has(&rt, "live-status-withheld"));
}

#[test]
fn the_slot_hands_the_host_where_it_was_laid_out() {
    let mut rt = run(
        page(Locale::En, None, LiveFrame::Shown { pane: 4 }),
        view,
        false,
    );
    let slot = find(&rt, &live_frame_key(4)).rect;
    rt.frame(1.0 / 60.0);
    rt.update(|h, _| {
        let Some(LiveReport::Place { width, height, .. }) = h.placed.last().copied() else {
            panic!("the slot was not placed");
        };
        assert_eq!(width, slot[2].round() as i32);
        assert_eq!(height, slot[3].round() as i32);
    });
}

#[test]
fn forgetting_a_connector_is_offered_in_the_palette_in_every_language() {
    let mut titles = Vec::new();
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let table = live_bindings(locale);
        let forget = table
            .iter()
            .find(|b| b.intent(None) == Some(LiveIntent::Revoke(0)))
            .unwrap_or_else(|| panic!("no forget entry in {locale:?}"));
        let title = format!("{:?}", forget.reach);
        assert!(!titles.contains(&title), "{title} repeats a language");
        titles.push(title);
    }
}

#[test]
fn a_prompt_is_drawn_above_the_native_pane_never_over_it() {
    let consent = LivePrompt::Consent {
        servers: vec![McpServerId::new("crm")],
    };
    let confirm = LivePrompt::Confirm {
        server: McpServerId::new("crm"),
        tool: McpToolName::new("close_deal"),
        summary: vec![("deal".to_owned(), "Acme".to_owned())],
        connector: false,
    };
    for asked in [consent, confirm] {
        let rt = run(
            page(Locale::En, Some(asked), LiveFrame::Shown { pane: 5 }),
            view,
            false,
        );
        let prompt = find(&rt, "live-prompt").rect;
        let slot = find(&rt, &live_frame_key(5)).rect;
        assert!(
            prompt[1] + prompt[3] <= slot[1],
            "the prompt ends before the pane begins"
        );
    }
}

#[test]
fn refresh_data_shows_with_the_frame_and_asks_the_host() {
    let mut rt = run(
        page(Locale::Fr, None, LiveFrame::Shown { pane: 3 }),
        view,
        false,
    );
    assert!(has(&rt, "live-refresh"));
    click(&mut rt, "live-refresh");
    rt.update(|h, _| assert_eq!(h.intents, [LiveIntent::Refresh]));
    let rt = run(page(Locale::En, None, LiveFrame::Pending), view, false);
    assert!(!has(&rt, "live-refresh"));
    assert!(
        live_bindings(Locale::Nl)
            .iter()
            .any(|b| b.intent(None) == Some(LiveIntent::Refresh))
    );
}
