// The share panel the instance refused this session: it says sharing is
// not available here with the instance's reason, in place of the reason a
// live panel gives, and a refused link is told under Create link.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::drive::share::ShareOffer;

use crate::drive_share_panel::{host, panel, view};
use crate::work_support::{find, has, run};

#[test]
fn a_refused_panel_says_sharing_is_not_available_with_the_reason() {
    let mut p = panel(Locale::En);
    p.offer = ShareOffer::Refused;
    p.refusal = Some("You do not have access to this.".to_owned());
    p.links_offered = true;
    let rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "share-refused").label.as_deref(),
        Some("Sharing is not available from this session: You do not have access to this.")
    );
    assert!(!has(&rt, "share-reason"));
    assert!(has(&rt, "share-link-create"), "Create link is drawn, shut");
    assert!(!has(&rt, "share-link-revoke-l1"));
}

#[test]
fn a_refused_link_is_told_under_create_link() {
    let mut p = panel(Locale::En);
    p.link_refused = Some("You do not have access to this.".to_owned());
    let rt = run(host(p), view, false);
    assert_eq!(
        find(&rt, "share-link-refused").label.as_deref(),
        Some("The link was not made: You do not have access to this.")
    );
}
