// The Drive's scenes: the phone fed the answers its client would send, then
// pressed as a person would, so each picture is a state the section reaches
// by itself.

use chrono::TimeDelta;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::{Destination, PhoneState, bind};
use systemprompt_ui_sections::drive::model::{
    Access, Comment, DocKind, DriveOpened, DriveScope, Entry, EntryKind, Listing, RenderedPage,
    Revision,
};
use systemprompt_ui_sections::drive::sharing::{Grant, Invite, PublicLink, Sharing};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveBody, DriveIntent, DriveProblem,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{COMPACT, minutes_ago, now, signed_in};

pub(crate) const NOTES: &str = "00000000-0000-4000-8000-0000000000d1";
pub(crate) const BRIEF: &str = "00000000-0000-4000-8000-0000000000d2";
pub(crate) const PLANS: &str = "00000000-0000-4000-8000-0000000000f1";

const PROSE: &str = "# Launch notes\n\nThe rollout starts **Monday**. Three things first:\n\n- Freeze \
                     the schema\n- Brief support\n- Draft the announcement\n\n## Risks\n\nThe \
                     importer is slow on large tenants; see `docs/importer.md`.\n";

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

// What the client would send back, heard as the poll hears it.
pub(crate) fn hear(state: &mut PhoneState, heard: DriveAnswer) {
    bind::apply(state, Update::Drive(Box::new(heard)));
}

pub(crate) fn entry(id: &str, name: &str, kind: EntryKind, minutes: i64) -> Entry {
    Entry {
        id: at(id),
        kind,
        name: name.to_owned(),
        owner: "Ada Lovelace".to_owned(),
        modified: Some(minutes_ago(minutes)),
        size: (!matches!(kind, EntryKind::Folder)).then_some(48_200),
        access: Access::Own,
    }
}

pub(crate) fn listing() -> Listing {
    Listing {
        entries: vec![
            entry(PLANS, "Plans", EntryKind::Folder, 4_000),
            entry(
                NOTES,
                "Launch notes.md",
                EntryKind::Document(DocKind::Markdown),
                30,
            ),
            entry(
                BRIEF,
                "Customer brief.docx",
                EntryKind::Document(DocKind::Word),
                600,
            ),
            entry(
                "d3",
                "Q4 forecast.xlsx",
                EntryKind::Document(DocKind::Sheet),
                3_000,
            ),
            entry(
                "d4",
                "Kickoff.pptx",
                EntryKind::Document(DocKind::Slides),
                9_000,
            ),
            entry(
                "d5",
                "Contract.pdf",
                EntryKind::Document(DocKind::Pdf),
                20_000,
            ),
        ],
        more: false,
    }
}

// The Drive entered at the person's own files, still reading.
pub(crate) fn drive_loading() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.go(Destination::Documents);
    state.drive_intent(DriveIntent::Show(DriveScope::Mine));
    state
}

pub(crate) fn drive() -> PhoneState {
    let mut state = drive_loading();
    hear(
        &mut state,
        DriveAnswer::Listed {
            listing: listing(),
            extends: false,
        },
    );
    state
}

pub(crate) fn drive_empty() -> PhoneState {
    let mut state = drive_loading();
    hear(
        &mut state,
        DriveAnswer::Listed {
            listing: Listing::default(),
            extends: false,
        },
    );
    state
}

pub(crate) fn drive_error() -> PhoneState {
    let mut state = drive_loading();
    hear(
        &mut state,
        DriveAnswer::Refused {
            asked: DriveAsked::Read,
            problem: DriveProblem::Unreachable,
        },
    );
    state
}

pub(crate) fn drive_folder() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::Open(at(PLANS)));
    hear(
        &mut state,
        DriveAnswer::Listed {
            listing: Listing {
                entries: vec![entry(
                    "d6",
                    "Roadmap.md",
                    EntryKind::Document(DocKind::Markdown),
                    90,
                )],
                more: false,
            },
            extends: false,
        },
    );
    state
}

pub(crate) fn drive_menu() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::ToggleMenu(at(NOTES)));
    state
}

pub(crate) fn drive_create() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::AskCreate);
    state
}

pub(crate) fn drive_rename() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::AskRename(at(NOTES)));
    state
}

pub(crate) fn drive_trash() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::AskTrash(at(NOTES)));
    state
}

// An upload asked of a device with no file picker.
pub(crate) fn drive_refused() -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::Upload);
    state
}

pub(crate) fn opened(id: &str, name: &str, kind: DocKind, body: DriveBody) -> PhoneState {
    let mut state = drive();
    state.drive_intent(DriveIntent::Open(at(id)));
    hear(
        &mut state,
        DriveAnswer::Opened(Box::new(DriveOpened {
            id: at(id),
            name: name.to_owned(),
            kind,
            access: Access::Own,
            path: Some("Plans / Launch".to_owned()),
            head: at("r3"),
        })),
    );
    hear(&mut state, DriveAnswer::Body { id: at(id), body });
    hear(
        &mut state,
        DriveAnswer::Comments {
            id: at(id),
            comments: vec![
                Comment {
                    id: at("c1"),
                    author: "Grace Hopper".to_owned(),
                    body: "Is Monday firm? Support needs two days of notice.".to_owned(),
                    at: Some(now() - TimeDelta::hours(3)),
                    resolved: false,
                    reply: false,
                    anchor: None,
                    parent: None,
                },
                Comment {
                    id: at("c2"),
                    author: "Ada Lovelace".to_owned(),
                    body: "Firm. I have told them.".to_owned(),
                    at: Some(now() - TimeDelta::hours(2)),
                    resolved: false,
                    reply: true,
                    anchor: None,
                    parent: Some(at("c1")),
                },
            ],
        },
    );
    state
}

pub(crate) fn drive_markdown() -> PhoneState {
    opened(
        NOTES,
        "Launch notes.md",
        DocKind::Markdown,
        DriveBody::Markdown(PROSE.to_owned()),
    )
}

pub(crate) fn drive_text() -> PhoneState {
    let body = DriveBody::Text("host = acme.example\nretries = 3\ntimeout_s = 30\n".to_owned());
    opened(NOTES, "settings.txt", DocKind::Text, body)
}

pub(crate) fn drive_page() -> PhoneState {
    let page = RenderedPage {
        html: "<p>Customer brief</p>".to_owned(),
        policy: None,
    };
    opened(
        BRIEF,
        "Customer brief.docx",
        DocKind::Word,
        DriveBody::Page(page),
    )
}

pub(crate) fn drive_document_loading() -> PhoneState {
    opened(
        NOTES,
        "Launch notes.md",
        DocKind::Markdown,
        DriveBody::Loading,
    )
}

pub(crate) fn drive_no_preview() -> PhoneState {
    opened("d5", "Contract.pdf", DocKind::Pdf, DriveBody::Unreadable)
}

pub(crate) fn drive_comments() -> PhoneState {
    let mut state = drive_markdown();
    state.drive_intent(DriveIntent::ShowComments);
    state
}

pub(crate) fn drive_revisions() -> PhoneState {
    let mut state = drive_markdown();
    state.drive_intent(DriveIntent::ShowRevisions);
    hear(
        &mut state,
        DriveAnswer::Revisions {
            id: at(NOTES),
            revisions: vec![
                Revision {
                    id: at("r3"),
                    author: "Ada Lovelace".to_owned(),
                    message: Some("Added the risks".to_owned()),
                    at: Some(minutes_ago(30)),
                    by_agent: false,
                },
                Revision {
                    id: at("r2"),
                    author: "Scribe".to_owned(),
                    message: Some("Tidied the list".to_owned()),
                    at: Some(minutes_ago(3_000)),
                    by_agent: true,
                },
            ],
        },
    );
    state
}

pub(crate) fn drive_share() -> PhoneState {
    let mut state = drive_markdown();
    state.drive_intent(DriveIntent::AskShare(at(NOTES)));
    hear(
        &mut state,
        DriveAnswer::Access {
            id: at(NOTES),
            sharing: Box::new(Sharing {
                owner: "Ada Lovelace".to_owned(),
                grants: vec![Grant {
                    id: at("g1"),
                    user: Some(at("u-grace")),
                    name: "Grace Hopper".to_owned(),
                    level: Access::Edit,
                    inherited_from: None,
                }],
                links: vec![PublicLink {
                    id: at("l1"),
                    expires: Some(now() + TimeDelta::days(7)),
                    opened: 3,
                    protected: false,
                }],
                invites: vec![Invite {
                    id: at("i1"),
                    email: "lin@example.com".to_owned(),
                    level: Access::View,
                    claimed: false,
                }],
            }),
        },
    );
    state
}
