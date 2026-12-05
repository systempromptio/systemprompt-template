//! The reading every page starts from, made by hand: three instances with
//! the first signed in, a project of a dozen sessions with long and short
//! titles, every destination admitted and three models.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::{AccountStatus, AccountView};
use systemprompt_engine::store::{ProjectId, SessionId};
use systemprompt_identifiers::AccountId;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_models::session::{DiffSummary, JsonMap, Session};
use systemprompt_ui_desktop::live::effect::Listed;
use systemprompt_ui_screens::build::destinations::DestinationsModel;

use super::super::states::decode;
use super::super::{Observed, SceneError};

pub(super) const PROJECT: &str = "/work/acme/launch-programme";

const ADMITTED: [&str; 4] = ["notifications", "brain", "governance", "drive"];

pub(super) const TITLES: [&str; 12] = [
    "Launch plan",
    "Rewrite the onboarding checklist so every new starter has the same first week",
    "Fix flaky test",
    "Quarterly governance review for the platform team and the security office",
    "Draft release notes",
    "Q3",
    "Migrate the billing service off the legacy queue",
    "Customer interview notes, Rotterdam",
    "Tidy imports",
    "Investigate why the nightly export to the data warehouse stops at 02:00 on Sundays",
    "Pricing page copy",
    "Retro",
];

const INSTANCES: [(&str, &str, &str); 3] = [
    ("acct-acme", "Acme", "https://acme.example"),
    (
        "acct-northwind",
        "Northwind Traders, European operations",
        "https://northwind-traders-europe.example",
    ),
    ("acct-lab", "Lab", "https://lab.example"),
];

fn accounts() -> AccountsSnapshot {
    let views = INSTANCES
        .iter()
        .enumerate()
        .map(|(n, (id, label, url))| AccountView {
            id: AccountId::new(*id),
            label: (*label).to_owned(),
            url: (*url).to_owned(),
            user: None,
            org: None,
            status: if n == 2 {
                AccountStatus::SignedOut
            } else {
                AccountStatus::SignedIn
            },
            active: n == 0,
            fingerprint: None,
            pinned: None,
            trusted: true,
        })
        .collect();
    AccountsSnapshot {
        accounts: views,
        active: Some(AccountId::new(INSTANCES[0].0)),
        ..AccountsSnapshot::default()
    }
}

pub(super) fn session(n: usize, title: &str) -> Result<Session, SceneError> {
    // Why: discard-ok: a fixture index is far below i64::MAX.
    let at = i64::try_from(n).unwrap_or_default();
    Ok(Session {
        id: SessionId::parse(&format!("ses_{:026x}", n + 1))?,
        project_id: ProjectId::parse(&format!("prj_{:026x}", 1))?,
        parent_id: None,
        directory: PROJECT.into(),
        title: title.to_owned(),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: 1,
        updated_at: 1_000 - at,
        archived_at: None,
    })
}

fn models() -> Result<Vec<ModelSpec>, SceneError> {
    [
        ("sonnet", "Claude Sonnet"),
        ("opus", "Claude Opus"),
        ("haiku", "Claude Haiku"),
    ]
    .into_iter()
    .map(|(id, name)| decode(serde_json::json!({ "id": id, "name": name, "protocol": "messages" })))
    .collect()
}

pub fn observed() -> Result<Observed, SceneError> {
    let roots = TITLES
        .iter()
        .enumerate()
        .map(|(n, title)| session(n, title))
        .collect::<Result<Vec<_>, _>>()?;
    let first = session(0, TITLES[0])?;
    Ok(Observed {
        accounts: accounts(),
        default_instance: Some("https://systemprompt.io".to_owned()),
        project: PROJECT.into(),
        sync: None,
        enabled: Some(ADMITTED.iter().map(|id| (*id).to_owned()).collect()),
        offer: DestinationsModel::unstated(),
        listed: Listed {
            roots,
            children: Vec::new(),
        },
        models: models()?,
        session: first,
    })
}
