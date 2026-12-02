//! The working pane drawn in each of the four languages.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_tour::probe::{find, tokens};

use super::{
    ArtifactBody, ArtifactHost, ArtifactIntent, ArtifactView, FormDraft, VERSION_KEY, artifact,
};

const PANE: (f32, f32) = (480.0, 900.0);

struct App {
    view: ArtifactView,
    draft: FormDraft,
}

const fn draft(app: &mut App) -> &mut FormDraft {
    &mut app.draft
}

const fn send(_: &mut App, _: ArtifactIntent) {}

fn app(locale: Locale) -> App {
    App {
        view: ArtifactView {
            id: "art_1".to_owned(),
            title: "Plan".to_owned(),
            version: 3,
            body: ArtifactBody::Text {
                markdown: String::new(),
            },
            locale,
        },
        draft: FormDraft::default(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let host = ArtifactHost { draft, send };
    artifact(
        tokens(Embedded::Systemprompt, false),
        (&app.view, &app.draft),
        &mut layer,
        host,
        SizeClass::Regular,
    )
}

fn label(locale: Locale) -> String {
    let mut rt = Runtime::new(app(locale), view, PANE, Env::new(false, 2.0));
    rt.frame(0.0);
    find(&rt, VERSION_KEY).label.unwrap_or_default()
}

#[test]
fn the_view_speaks_each_language() {
    let expected = [
        (Locale::En, "Version 3"),
        (Locale::Es, "Versión 3"),
        (Locale::Fr, "Version 3"),
        (Locale::Nl, "Versie 3"),
    ];
    for (locale, words) in expected {
        assert_eq!(label(locale), words, "{locale:?}");
    }
}
