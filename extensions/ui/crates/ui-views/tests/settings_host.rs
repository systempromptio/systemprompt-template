// The settings test host: everything the page reads, the text it owns, and
// the intents a press sent. Opening and going back change the section as
// the real host does through the route.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{GovernanceIntent, LiveLine, PageLoad, PolicySource};
use systemprompt_ui_views::settings::{
    AboutFacts, AccountFacts, AgentRow, CatalogSource, ModelChoice, RuleDraft, RuleRow, SaveBook,
    ServerRow, ServerState, SettingsCatalog, SettingsHost, SettingsIntent, SettingsModel,
    SettingsOffers, SettingsSection, SkillRow, ThemeChoice, settings,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct SettingsApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub sections: Vec<SettingsSection>,
    pub offer_brand: bool,
    pub section: Option<SettingsSection>,
    pub load: PageLoad,
    pub account: AccountFacts,
    pub models: Vec<ModelChoice>,
    pub default_model: Option<RowRef>,
    pub rules: Vec<RuleRow>,
    pub catalog: SettingsCatalog,
    pub draft: RuleDraft,
    pub theme: ThemeChoice,
    pub about: AboutFacts,
    pub search: TextEdit,
    pub saves: SaveBook,
    pub reduced: bool,
    pub intents: Vec<SettingsIntent>,
}

fn rule(id: &str, rule: Rule, source: PolicySource, editable: bool) -> RuleRow {
    RuleRow {
        id: RowRef(id.to_owned()),
        rule,
        source,
        editable,
    }
}

fn server(name: &str, source: CatalogSource, state: ServerState) -> ServerRow {
    ServerRow {
        id: RowRef(name.to_owned()),
        name: name.to_owned(),
        source,
        state,
    }
}

fn agent(name: &str, source: CatalogSource, primary: bool) -> AgentRow {
    AgentRow {
        id: RowRef(name.to_owned()),
        name: name.to_owned(),
        source,
        description: Some(format!("The {name} agent")),
        primary,
    }
}

pub(crate) fn catalog() -> SettingsCatalog {
    SettingsCatalog {
        servers: vec![
            server(
                "docs",
                CatalogSource::Instance,
                ServerState::Connected { tools: 4 },
            ),
            server("tickets", CatalogSource::Instance, ServerState::NeedsSignIn),
            server(
                "local",
                CatalogSource::Project,
                ServerState::Failed {
                    cause: "the command npx was not found".to_owned(),
                },
            ),
            server("search", CatalogSource::Project, ServerState::Connecting),
        ],
        agents: vec![
            agent("build", CatalogSource::BuiltIn, true),
            agent("reviewer", CatalogSource::Instance, true),
            agent("explore", CatalogSource::Project, false),
        ],
        skills: vec![SkillRow {
            id: RowRef("release".to_owned()),
            name: "release".to_owned(),
            source: CatalogSource::Instance,
            description: "Cut a release the way this team does".to_owned(),
        }],
        default_agent: Some(RowRef("build".to_owned())),
    }
}

impl SettingsApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            sections: SettingsSection::ALL.to_vec(),
            offer_brand: true,
            section: (!size.is_compact()).then_some(SettingsSection::Account),
            load: PageLoad::Ready,
            account: AccountFacts {
                line: LiveLine {
                    locale: systemprompt_ui_views::components::locale::Locale::En,
                    instance: InstanceName::Label("Production".to_owned()),
                    sync: SyncLine::Synced {
                        ago: Ago::Minutes(3),
                    },
                    policy: PolicySource::Organisation,
                    scope: "Engineering role".to_owned(),
                    last: None,
                },
                host: "acme.systemprompt.io".to_owned(),
                user: Some("dana@acme.example".to_owned()),
                organisation: Some("Acme".to_owned()),
            },
            models: vec![
                ModelChoice {
                    id: RowRef("sonnet".to_owned()),
                    name: "Claude Sonnet".to_owned(),
                    provider: "Anthropic".to_owned(),
                },
                ModelChoice {
                    id: RowRef("gpt".to_owned()),
                    name: "GPT-5".to_owned(),
                    provider: "OpenAI".to_owned(),
                },
            ],
            default_model: Some(RowRef("sonnet".to_owned())),
            rules: vec![
                rule(
                    "r1",
                    Rule::new("bash", "git *", Action::Allow),
                    PolicySource::User,
                    true,
                ),
                rule(
                    "r2",
                    Rule::new("bash", "rm -rf *", Action::Deny),
                    PolicySource::Organisation,
                    false,
                ),
                rule(
                    "r3",
                    Rule::new("webfetch", "*", Action::Ask),
                    PolicySource::Project,
                    true,
                ),
            ],
            catalog: catalog(),
            draft: RuleDraft::default(),
            theme: ThemeChoice::System,
            about: AboutFacts {
                version: "0.70.0".to_owned(),
                build: "2026-11-30 a1b2c3d".to_owned(),
                core: "0.87.0".to_owned(),
            },
            search: TextEdit::default(),
            saves: SaveBook::default(),
            reduced: false,
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut SettingsApp, intent: SettingsIntent) {
    match &intent {
        SettingsIntent::OpenSection(section) => app.section = Some(*section),
        SettingsIntent::Back => app.section = None,
        SettingsIntent::SetDraftAction(action) => app.draft.action = *action,
        SettingsIntent::AddRule => app.draft.tried = true,
        _ => {},
    }
    app.intents.push(intent);
}

fn ignore(_: &mut SettingsApp, _: GovernanceIntent) {}

pub(crate) fn host() -> SettingsHost<SettingsApp> {
    SettingsHost {
        send: apply,
        governance: ignore,
        permission: |a| &mut a.draft.permission,
        pattern: |a| &mut a.draft.pattern,
        search: |a| &mut a.search,
    }
}

pub(crate) fn view(app: &SettingsApp, cx: &mut Cx<SettingsApp>) -> El {
    cx.reduced_motion(app.reduced);
    let model = SettingsModel {
        offers: SettingsOffers {
            sections: &app.sections,
            brand: app.offer_brand,
        },
        section: app.section,
        load: app.load.clone(),
        account: &app.account,
        models: &app.models,
        default_model: app.default_model.clone(),
        rules: &app.rules,
        catalog: &app.catalog,
        draft: &app.draft,
        theme: app.theme,
        brand: app.brand,
        about: &app.about,
        search: &app.search,
        saves: &app.saves,
        reduced_motion: app.reduced,
    };
    settings(app.tokens(), &model, app.size, host())
}
