//! The governance detail drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_screens::destinations::DestinationAdmission;

use super::{GovernanceDetail, GovernanceIntent, LiveLine, PageLoad, PolicySource, detail};

// Why: a desktop window, wide enough that no label truncates.
const WINDOW: (f32, f32) = (1280.0, 800.0);
const SCALE: f32 = 2.0;

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn label<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El, key: &str) -> String {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.label)
        .unwrap_or_default()
}

fn ignore(_: &mut GovernanceDetail, _: GovernanceIntent) {}

fn view(model: &GovernanceDetail, _: &mut Cx<GovernanceDetail>) -> El {
    detail(tokens(), model, SizeClass::Regular, ignore)
}

fn model(locale: Locale) -> GovernanceDetail {
    GovernanceDetail {
        admission: DestinationAdmission::Admitted,
        load: PageLoad::Ready,
        line: LiveLine {
            instance: InstanceName::Label("Acme".to_owned()),
            sync: SyncLine::Syncing,
            policy: PolicySource::Instance,
            scope: "Acme".to_owned(),
            last: None,
            locale,
        },
        applied: Vec::new(),
        decisions: Vec::new(),
        ask: false,
        wide: crate::governance::DecisionsWide::default(),
    }
}

#[test]
fn the_detail_speaks_each_language() {
    let want = [
        (Locale::En, "Rules for this session", "No decisions yet."),
        (
            Locale::Es,
            "Reglas de esta sesión",
            "Aún no hay decisiones.",
        ),
        (
            Locale::Fr,
            "Règles de cette session",
            "Aucune décision pour l'instant.",
        ),
        (
            Locale::Nl,
            "Regels voor deze sessie",
            "Nog geen beslissingen.",
        ),
    ];
    for (locale, rules, none) in want {
        assert_eq!(label(model(locale), view, "governance-rules"), rules);
        assert_eq!(label(model(locale), view, "decisions-empty"), none);
    }
}
