// The host every knowledge access test drives: the panel, the add field,
// the subjects the field offers, the size class and the intents sent.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::mention_field::{MentionState, Person};
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::access::{
    AccessGrantLine, AccessPhase, GrantLevel, GrantSource, GrantSubject, GrantSubjectKind,
    KnowledgeAccessFields, KnowledgeAccessHost, KnowledgeAccessIntent, KnowledgeAccessView,
    KnowledgeGrantTarget, knowledge_access,
};

use crate::work_support::{BRAND, tokens};

pub(crate) struct Host {
    pub(crate) view: KnowledgeAccessView,
    pub(crate) add: MentionState,
    pub(crate) found: Vec<Person>,
    pub(crate) size: SizeClass,
    pub(crate) intents: Vec<KnowledgeAccessIntent>,
}

fn add(h: &mut Host) -> &mut MentionState {
    &mut h.add
}
fn send(h: &mut Host, i: KnowledgeAccessIntent) {
    h.intents.push(i);
}

pub(crate) fn view(h: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(BRAND, false);
    let fields = KnowledgeAccessFields {
        add: &h.add,
        found: &h.found,
        size: h.size,
    };
    let mut layer = Vec::new();
    let body = knowledge_access(
        t,
        &h.view,
        fields,
        KnowledgeAccessHost { add, send },
        &mut layer,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(body)
        .children(layer)
}

pub(crate) fn subject(kind: GrantSubjectKind, id: &str, name: &str) -> GrantSubject {
    GrantSubject {
        kind,
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

pub(crate) fn panel(locale: Locale, mine: GrantLevel) -> KnowledgeAccessView {
    let mut p = KnowledgeAccessView::new("Onboarding", "Handbook", locale);
    p.target = KnowledgeGrantTarget::Document {
        parent: "Handbook".to_owned(),
    };
    p.phase = AccessPhase::Ready;
    p.mine = Some(mine);
    p.grants = vec![
        AccessGrantLine {
            subject: subject(GrantSubjectKind::Group, "sales", "Sales"),
            level: GrantLevel::Read,
            source: GrantSource::Inherited {
                from: "Handbook".to_owned(),
            },
        },
        AccessGrantLine {
            subject: subject(GrantSubjectKind::User, "u-ana", "Ana"),
            level: GrantLevel::Write,
            source: GrantSource::Own,
        },
    ];
    p
}

pub(crate) fn host(view: KnowledgeAccessView) -> Host {
    Host {
        view,
        add: MentionState::default(),
        found: vec![Person {
            id: "u-bo".to_owned(),
            name: "Bo".to_owned(),
        }],
        size: SizeClass::Regular,
        intents: Vec::new(),
    }
}
