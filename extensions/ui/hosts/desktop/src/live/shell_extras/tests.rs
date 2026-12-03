//! The shell extras held to their behaviour: the welcome's phrase, compose,
//! the saved project order and the thumbnails the server answers.

use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, AccountView};
use systemprompt_drive::client::DriveThumbnail;
use systemprompt_harness::client::instances::InstanceLedger;
use systemprompt_identifiers::engine::ProjectId;
use systemprompt_models::documents::client::ThumbnailSize;
use systemprompt_ui_views::frame::projects::{ProjectOrderIntent, SidebarProject};
use systemprompt_ui_views::home::hero::HeroIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::{ExtrasHost, ProjectMove, ShellExtras, hero_intent, project_host};
use crate::platform::thumbs::{ThumbKey, Thumbs, decode};

struct Host {
    extras: ShellExtras,
    ledger: InstanceLedger,
    focused: usize,
    opened: Vec<ProjectId>,
    added: usize,
    retried: usize,
}

impl ExtrasHost for Host {
    fn extras(&mut self) -> &mut ShellExtras {
        &mut self.extras
    }

    fn focus_composer(&mut self) {
        self.focused += 1;
    }

    fn open_project(&mut self, project: &ProjectId) {
        self.opened.push(project.clone());
    }

    fn save_order(&mut self, change: &ProjectMove) {
        change.on(&mut self.ledger);
    }

    fn add_project(&mut self) {
        self.added += 1;
    }

    fn retry_projects(&mut self) {
        self.retried += 1;
    }
}

fn project(n: u8) -> ProjectId {
    ProjectId::parse(&format!("prj_{n:026x}")).unwrap_or_else(|e| panic!("{e}"))
}

fn listed(ids: &[u8]) -> Vec<SidebarProject> {
    ids.iter()
        .map(|n| SidebarProject {
            id: project(*n),
            name: format!("p{n}"),
            sessions: 1,
        })
        .collect()
}

fn account() -> AccountId {
    AccountId::new("acct-1")
}

fn host(ledger: InstanceLedger) -> Host {
    Host {
        extras: ShellExtras::default(),
        ledger,
        focused: 0,
        opened: Vec::new(),
        added: 0,
        retried: 0,
    }
}

// Why: the ledger knows the instance, as the window's does once the
// accounts are reconciled into it.
fn known() -> InstanceLedger {
    let mut ledger = InstanceLedger::default();
    ledger.reconcile(&[AccountView {
        id: account(),
        label: "acct".to_owned(),
        url: "https://acct.example".to_owned(),
        user: None,
        org: None,
        status: AccountStatus::SignedIn,
        active: true,
        fingerprint: None,
        pinned: None,
        trusted: true,
    }]);
    ledger
}

// Why: the projects shown as the window shows them: noted in the ledger,
// then sorted by it.
fn show(h: &mut Host, ids: &[u8]) {
    let projects = listed(ids);
    let shown: Vec<ProjectId> = projects.iter().map(|p| p.id.clone()).collect();
    h.ledger.note_projects(&account(), &shown);
    h.extras.projects.show(&h.ledger, &account(), projects);
}

impl Host {
    fn save(&mut self, change: &ProjectMove) -> bool {
        change.on(&mut self.ledger)
    }
}

fn shown(h: &Host) -> Vec<ProjectId> {
    h.extras.projects.order.order()
}

#[test]
fn the_hero_phrase_holds_within_a_showing_and_changes_across_showings() {
    let mut h = host(known());
    let first = h.extras.hero.follow(true, true, 0.1);
    assert_eq!(h.extras.hero.follow(true, true, 0.9), first);
    assert_eq!(h.extras.hero.follow(false, true, 0.1), None);
    assert_eq!(h.extras.hero.showing(), None);
    let second = h.extras.hero.follow(true, true, 0.1);
    assert!(second.is_some());
    assert_ne!(second, first);
}

#[test]
fn compose_on_the_hero_focuses_the_composer() {
    let mut h = host(known());
    hero_intent(&mut h, HeroIntent::Compose);
    assert_eq!(h.focused, 1);
}

#[test]
fn a_reorder_is_saved_and_survives_a_re_read() {
    let mut h = host(known());
    show(&mut h, &[1, 2, 3]);
    let moved = project_host::<Host>().moved;
    moved(&mut h, 0, 2);
    assert_eq!(shown(&h), vec![project(2), project(3), project(1)]);
    let send = project_host::<Host>().send;
    send(
        &mut h,
        ProjectOrderIntent::MoveFirst(RowRef(project(3).to_string())),
    );
    assert_eq!(shown(&h), vec![project(3), project(2), project(1)]);
    let mut again = host(h.ledger.clone());
    show(&mut again, &[1, 2, 3]);
    assert_eq!(shown(&again), vec![project(3), project(2), project(1)]);
}

#[test]
fn a_project_seen_later_joins_the_end_of_the_saved_order() {
    let mut h = host(known());
    show(&mut h, &[1, 2]);
    let change = h.extras.projects.moved(0, 1);
    assert!(change.is_some_and(|c| h.save(&c)));
    show(&mut h, &[4, 1, 2]);
    assert_eq!(shown(&h), vec![project(2), project(1), project(4)]);
}

#[test]
fn pressing_a_project_opens_it() {
    let mut h = host(known());
    show(&mut h, &[5]);
    let pressed = project_host::<Host>().pressed;
    pressed(&mut h, 0);
    assert_eq!(h.opened, vec![project(5)]);
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    let written = RgbaImage::new(width, height).write_to(&mut out, ImageFormat::Png);
    assert!(written.is_ok());
    out.into_inner()
}

#[test]
fn the_servers_png_thumbnail_decodes_at_each_planned_size() {
    for size in [
        ThumbnailSize::Small,
        ThumbnailSize::Medium,
        ThumbnailSize::Large,
    ] {
        let edge = size.max_edge();
        let bytes = png(edge, edge / 2);
        assert_eq!(
            decode(&bytes).map(|(w, h, _)| (w, h)),
            Some((edge, edge / 2))
        );
        let mut thumbs = Thumbs::default();
        let key = ThumbKey {
            document: "doc".to_owned(),
            revision: edge.to_string(),
        };
        let answer = DriveThumbnail::Image {
            bytes,
            content_type: Some("image/png".to_owned()),
            tag: None,
            size,
        };
        assert!(thumbs.answered(key.clone(), &answer).is_some());
        assert!(thumbs.image(&key).is_some());
    }
}

#[test]
fn add_project_opens_the_folder_picker_and_retry_reads_again() {
    let mut host = host(InstanceLedger::default());
    let send = project_host::<Host>().send;
    send(&mut host, ProjectOrderIntent::Add);
    send(&mut host, ProjectOrderIntent::Retry);
    send(&mut host, ProjectOrderIntent::OpenOther);
    assert_eq!((host.added, host.retried), (1, 1));
    assert!(host.opened.is_empty(), "no «other» row to open");
}
