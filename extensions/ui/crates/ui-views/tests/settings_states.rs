// Settings' page states at every size: loading as skeleton rows at the
// content's row height with the heading where it lands (zero shift), a read
// that failed with its cause and a retry as a callout, offline as the last
// content with no banner of its own, and a refusal by policy as a callout
// with the way to ask for access.

use systemprompt_engine::config::{Action, Rule};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{PageLoad, PolicyRefusal, PolicySource, touch_height};
use systemprompt_ui_views::settings::{SECTION_HEADING, SettingsSection};

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{assert_state, find, has, matrix, run, sizes, tokens};

fn with(
    load: PageLoad,
    size: SizeClass,
    width: f32,
    brand: systemprompt_ui_views::components::theme::Embedded,
    dark: bool,
) -> SettingsApp {
    let mut app = SettingsApp::new(brand, dark, size, width);
    app.section = Some(SettingsSection::Account);
    app.load = load;
    app
}

fn refusal() -> PolicyRefusal {
    PolicyRefusal {
        rule: Rule::new("settings", "*", Action::Deny),
        source: PolicySource::Organisation,
        scope: "every setting on this device".to_owned(),
    }
}

#[test]
fn loading_holds_the_final_geometry() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let t = tokens(brand, dark);
            let loading = run(
                with(PageLoad::Loading, size, window.0, brand, dark),
                view,
                window,
                dark,
            );
            let ready = run(
                with(PageLoad::Ready, size, window.0, brand, dark),
                view,
                window,
                dark,
            );
            assert_eq!(find(&loading, "settings-loading").role, "status");
            assert_eq!(
                find(&loading, SECTION_HEADING).rect,
                find(&ready, SECTION_HEADING).rect,
                "the heading does not move when the section arrives"
            );
            let placeholder = find(&loading, "settings-loading-row-0").rect;
            assert!(
                (placeholder[3] - touch_height(t, size)).abs() < 0.5,
                "a placeholder row is a content row tall"
            );
            let first = find(&ready, "account").rect;
            assert!(
                (first[1] - placeholder[1]).abs() < 0.5,
                "the section lands where its placeholders stood"
            );
        }
    }
}

#[test]
fn failed_offline_and_refused_each_say_why_and_what_next() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let failed = run(
                with(
                    PageLoad::Failed {
                        cause: "The instance did not answer".to_owned(),
                    },
                    size,
                    window.0,
                    brand,
                    dark,
                ),
                view,
                window,
                dark,
            );
            assert_state(&failed, size);
            assert!(has(&failed, "settings-retry"));
            let state = find(&failed, "settings-failed");
            assert!(
                format!("{:?}", state.description).contains("did not answer"),
                "the callout says the cause"
            );

            let offline = run(
                with(PageLoad::Offline, size, window.0, brand, dark),
                view,
                window,
                dark,
            );
            assert!(
                !has(&offline, "settings-offline") && has(&offline, "fact-address"),
                "offline keeps the last content and leaves the strip to the frame"
            );

            let refused = run(
                with(PageLoad::Refused(refusal()), size, window.0, brand, dark),
                view,
                window,
                dark,
            );
            assert_state(&refused, size);
            assert_eq!(find(&refused, "settings-refused").role, "status");
            assert!(
                has(&refused, "settings-ask"),
                "a refusal offers Ask for access"
            );
        }
    }
}
