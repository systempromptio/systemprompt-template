// The instances test host: the page with its edits, the pill, the lapse
// banner and the expiry dialog in one window, each intent recorded.

use systemprompt_ui_views::accounts::{
    AccountsIntent, ExpiryNotice, InstanceRow, InstanceStatus, InstancesEdits, InstancesHost,
    InstancesPage, LapseCause, LapseNotice, PillInstance, PillModel, expiry_dialog, instance_pill,
    instances_page, lapse_banner,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct AccountsApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub page: InstancesPage,
    pub edits: InstancesEdits,
    pub pill: PillModel,
    pub lapse: Option<LapseNotice>,
    pub expiry: Option<ExpiryNotice>,
    pub intents: Vec<AccountsIntent>,
    pub moves: Vec<(usize, usize)>,
}

impl InstancesHost for AccountsApp {
    fn instances_edits(&mut self) -> &mut InstancesEdits {
        &mut self.edits
    }

    fn instances_send(&mut self, intent: AccountsIntent) {
        self.intents.push(intent);
    }

    fn instances_reorder(&mut self, from: usize, to: usize) {
        self.moves.push((from, to));
        let row = self.page.rows.remove(from);
        self.page.rows.insert(to, row);
    }
}

pub(crate) fn id(name: &str) -> RowRef {
    RowRef(name.to_owned())
}

pub(crate) fn instance(name: &str, status: InstanceStatus, active: bool) -> InstanceRow {
    InstanceRow {
        id: id(name),
        label: format!("Instance {name}"),
        host: format!("{name}.example.com"),
        user: Some("ada@example.com".to_owned()),
        status,
        active,
        synced: None,
    }
}

pub(crate) fn rows() -> Vec<InstanceRow> {
    vec![
        instance("a", InstanceStatus::SignedIn, true),
        instance("b", InstanceStatus::SignedIn, false),
        instance("c", InstanceStatus::Lapsed(LapseCause::Expired), false),
        instance("d", InstanceStatus::PersonExpired, false),
        instance("e", InstanceStatus::Unreachable, false),
        instance(
            "f",
            InstanceStatus::TooOld {
                version: "0.80.0".to_owned(),
                needs: "0.86.0".to_owned(),
            },
            false,
        ),
        instance("g", InstanceStatus::SignedOut, false),
        instance("h", InstanceStatus::Checking, false),
    ]
}

pub(crate) fn page(load: PageLoad) -> InstancesPage {
    InstancesPage {
        load,
        rows: rows(),
        ..InstancesPage::default()
    }
}

pub(crate) fn pill() -> PillModel {
    PillModel {
        current: Some(PillInstance {
            id: id("a"),
            label: "Instance a".to_owned(),
            status: InstanceStatus::SignedIn,
        }),
        others: vec![PillInstance {
            id: id("b"),
            label: "Instance b".to_owned(),
            status: InstanceStatus::SignedIn,
        }],
        ..PillModel::default()
    }
}

pub(crate) fn lapse(cause: LapseCause) -> LapseNotice {
    LapseNotice {
        id: id("a"),
        label: "Instance a".to_owned(),
        cause,
        waiting: false,
        outcome: None,
        can_switch: true,
        dismissible: false,
        locale: Locale::En,
    }
}

impl AccountsApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            page: page(PageLoad::Ready),
            edits: InstancesEdits::default(),
            pill: pill(),
            lapse: None,
            expiry: None,
            intents: Vec::new(),
            moves: Vec::new(),
        }
    }
}

fn record(app: &mut AccountsApp, intent: AccountsIntent) {
    app.intents.push(intent);
}

pub(crate) fn view(app: &AccountsApp, cx: &mut Cx<AccountsApp>) -> El {
    let t = tokens(app.brand, app.dark);
    let mut layer = Vec::new();
    let pill = instance_pill(t, &app.pill, app.size, record, &mut layer);
    let banner = app
        .lapse
        .as_ref()
        .map(|n| lapse_banner(t, n, app.size, record));
    let page = instances_page::<AccountsApp>(
        t,
        &app.page,
        &app.edits,
        (app.size, cx.is_reduced_motion()),
        &mut layer,
    );
    expiry_dialog(t, app.expiry.as_ref(), (app.size, record), &mut layer);
    let body = col()
        .key("accounts-host")
        .w_full()
        .h_full()
        .child(pill)
        .children(banner)
        .child(page);
    root(body, layer)
}
