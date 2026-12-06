//! An inline artifact's version line in each of the four languages.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El};
use systemprompt_ui_tour::probe::{find, tokens};

use super::fixture_tests::{InlineFixture, app, host, id, run, table};
use super::keys::part_key;

fn view_in(locale: Locale) -> fn(&InlineFixture, &mut Cx<InlineFixture>) -> El {
    match locale {
        Locale::En => |a, c| view(a, c, Locale::En),
        Locale::Es => |a, c| view(a, c, Locale::Es),
        Locale::Fr => |a, c| view(a, c, Locale::Fr),
        Locale::Nl => |a, c| view(a, c, Locale::Nl),
    }
}

fn view(app: &InlineFixture, _: &mut Cx<InlineFixture>, locale: Locale) -> El {
    let t = tokens(Embedded::Systemprompt, false);
    let art = app.state.get(&id()).expect("held");
    super::inline_artifact(t, (locale, app.size), art, (&app.edits, None), host())
}

#[test]
fn the_version_is_said_in_each_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let rt = run(app(SizeClass::Regular, Some(table())), view_in(locale));
        let said = find(&rt, &part_key("art_1", "version"))
            .label
            .unwrap_or_default();
        assert!(said.contains('2'), "{locale:?}: {said}");
        assert!(!said.contains('{'), "{locale:?}: {said}");
    }
}
