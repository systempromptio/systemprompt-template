//! The share panel as plain data: who has access and at which level, the
//! invitations still pending, the public links, and what the person may
//! change here, which the instance decides.

use systemprompt_identifiers::{DocumentId, DocumentInviteId, PublicLinkId, UserId};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::ShareWords as W;

/// A level of access a grant gives; `Owner` is the owner's alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShareLevel {
    #[default]
    View,
    Comment,
    Edit,
    Share,
    Owner,
}

impl ShareLevel {
    pub const GRANTED: [Self; 4] = [Self::View, Self::Comment, Self::Edit, Self::Share];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Comment => "comment",
            Self::Edit => "edit",
            Self::Share => "share",
            Self::Owner => "owner",
        }
    }

    #[must_use]
    pub fn word(self, locale: Locale) -> &'static str {
        let key = match self {
            Self::View => W::LevelView,
            Self::Comment => W::LevelComment,
            Self::Edit => W::LevelEdit,
            Self::Share => W::LevelShare,
            Self::Owner => W::Owner,
        };
        key.text(locale)
    }
}

/// What the person may change in the panel, as the instance answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShareOffer {
    #[default]
    Live,
    Level(ShareLevel),
    SignIn,
    Governance,
    // Why: the instance refused this session the share reads; `refusal`
    // holds its reason.
    Refused,
}

/// One person with access: granted here, or through a folder above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grantee {
    pub user: UserId,
    pub name: String,
    pub email: Option<String>,
    pub level: ShareLevel,
    pub folder: Option<String>,
}

/// An invitation to an email outside the company.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingInvite {
    pub id: DocumentInviteId,
    pub email: String,
    pub level: ShareLevel,
    pub expires: String,
    pub claimed: bool,
}

/// A public link that still opens the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicLinkLine {
    pub id: PublicLinkId,
    pub expires: String,
    pub opened: Option<LinkOpens>,
    pub password: bool,
}

/// How often a link was opened and when last, said in the app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkOpens {
    pub count: u32,
    pub last: String,
}

/// How the person's own session on the instance stands: none given,
/// ended, held, or waiting on its renewal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PersonState {
    #[default]
    Unavailable,
    Ended,
    On,
    Renewing,
}

/// An invitation just made: its address and the link that opens it, shown
/// once and never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeInvite {
    pub email: String,
    pub url: String,
}

/// What waits for the person's second press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Revoking {
    Link(PublicLinkId),
    Invite(DocumentInviteId),
}

/// The ownership transfer the sheet dialog asks about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerTransfer {
    pub to: UserId,
    pub name: String,
}

/// The share panel of one document. The host fills it from the Drive and
/// writes each answer back; the view only reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharePanel {
    pub locale: Locale,
    pub document: DocumentId,
    pub name: String,
    pub open: bool,
    pub loading: bool,
    pub owner: Option<String>,
    pub mine: bool,
    pub offer: ShareOffer,
    pub people: Vec<Grantee>,
    pub invites: Vec<PendingInvite>,
    pub links: Vec<PublicLinkLine>,
    pub links_offered: bool,
    pub new_link: Option<String>,
    pub roles: Option<UserId>,
    pub revoking: Option<Revoking>,
    pub transfer: Option<OwnerTransfer>,
    pub busy: bool,
    pub refusal: Option<String>,
    pub link_refused: Option<String>,
    pub person: PersonState,
    pub made_invite: Option<MadeInvite>,
    pub link_rule: Option<super::rules::LinkRule>,
}

impl SharePanel {
    pub fn new(document: DocumentId, name: impl Into<String>, locale: Locale) -> Self {
        Self {
            locale,
            document,
            name: name.into(),
            open: false,
            loading: false,
            owner: None,
            mine: false,
            offer: ShareOffer::Live,
            people: Vec::new(),
            invites: Vec::new(),
            links: Vec::new(),
            links_offered: false,
            new_link: None,
            roles: None,
            revoking: None,
            transfer: None,
            busy: false,
            refusal: None,
            link_refused: None,
            person: PersonState::Unavailable,
            made_invite: None,
            link_rule: None,
        }
    }

    #[must_use]
    pub const fn live(&self) -> bool {
        matches!(self.offer, ShareOffer::Live) && !self.busy
    }

    #[must_use]
    pub fn reason(&self) -> String {
        let l = self.locale;
        match self.offer {
            ShareOffer::Live => W::ReasonYou.text(l).to_owned(),
            ShareOffer::Level(level) => W::ReasonLevel.say(l, &[("level", level.word(l))]),
            ShareOffer::SignIn => W::ReasonSignIn.text(l).to_owned(),
            ShareOffer::Governance => W::ReasonGovernance.text(l).to_owned(),
            ShareOffer::Refused => W::ReasonRefused.say(
                l,
                &[("reason", self.refusal.as_deref().unwrap_or_default())],
            ),
        }
    }

    #[must_use]
    pub fn owner_name(&self) -> String {
        if self.mine {
            return W::You.text(self.locale).to_owned();
        }
        self.owner.clone().unwrap_or_default()
    }
}
