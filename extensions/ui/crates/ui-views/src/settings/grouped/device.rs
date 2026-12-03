//! The pages about this device and this build: notifications (what the
//! system allows, the switch, what arrives), updates, and About with its
//! labelled way to copy the diagnostics.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{
    Change, NoticeCategory, PushFacts, PushPermission, SettingsIntent, SettingsState, UpdateFacts,
    UpdateState,
};

use super::Send;
use super::parts::{Group, action, fact, held, press, set, switch};
use super::words::PageWords;

const fn permission(permission: PushPermission) -> PageWords {
    match permission {
        PushPermission::Granted => PageWords::Allowed,
        PushPermission::Denied => PageWords::NotAllowed,
        PushPermission::NotAsked => PageWords::NotAsked,
        PushPermission::Unknown => PageWords::NotKnown,
    }
}

const fn category(category: NoticeCategory) -> (PageWords, &'static str) {
    match category {
        NoticeCategory::Approvals => (PageWords::CatApprovals, "approvals"),
        NoticeCategory::Replies => (PageWords::CatReplies, "replies"),
        NoticeCategory::Runs => (PageWords::CatRuns, "runs"),
        NoticeCategory::Mentions => (PageWords::CatMentions, "mentions"),
    }
}

fn push_groups<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    push: &PushFacts,
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    let device = [("device", state.device.name(l))];
    let accent = t.kit.c.text_accent;
    let mut system = vec![fact(
        t,
        l,
        "permission",
        w(PageWords::Permission),
        w(permission(push.permission)),
    )];
    let note = match push.permission {
        PushPermission::Granted => PageWords::PermissionNote,
        PushPermission::NotAsked | PushPermission::Unknown => {
            let allow = press(send, SettingsIntent::AllowPush);
            system.push(action(
                t,
                "allow-push",
                w(PageWords::AllowPush),
                accent,
                allow,
            ));
            PageWords::PermissionNote
        },
        PushPermission::Denied => {
            let open = press(send, SettingsIntent::OpenNotificationSettings);
            let words = w(PageWords::OpenSystemSettings);
            system.push(action(t, "open-system-settings", words, accent, open));
            PageWords::DeniedNote
        },
    };
    let mut out = vec![
        Group::new("permission", system)
            .note(note.say(l, &device))
            .draw(t),
    ];
    let toggle = switch(
        t,
        "push",
        (w(PageWords::Push), None),
        push.on,
        set(send, Change::Push(!push.on)),
    );
    out.push(
        Group::new("push", vec![toggle])
            .note(PageWords::PushNote.say(l, &device))
            .draw(t),
    );
    if !push.categories.is_empty() {
        let rows = push
            .categories
            .iter()
            .map(|(which, on)| {
                let (words, id) = category(*which);
                let change = Change::Category(*which, !on);
                let key = format!("category-{id}");
                switch(t, &key, (w(words), None), *on, set(send, change))
            })
            .collect();
        out.push(
            Group::new("categories", rows)
                .header(w(PageWords::Categories))
                .draw(t),
        );
    }
    out
}

pub(super) fn notifications<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    send: Send<S>,
) -> Vec<El> {
    held(t, state, &state.push, send, |push| {
        push_groups(t, state, push, send)
    })
}

fn update_groups<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    update: &UpdateFacts,
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    let device = state.device.name(l);
    let (status, note) = match &update.state {
        UpdateState::Unknown => (None, None),
        UpdateState::Current => (Some(PageWords::UpToDate), None),
        UpdateState::Available => (Some(PageWords::UpdateAvailable), None),
        UpdateState::Required { minimum } => (
            Some(PageWords::UpdateRequired),
            Some(PageWords::MinimumNote.say(l, &[("version", minimum), ("device", device)])),
        ),
    };
    let mut facts = vec![
        fact(t, l, "version", w(PageWords::Version), &update.version),
        fact(t, l, "build", w(PageWords::Build), &update.build),
    ];
    if let Some(status) = status {
        facts.push(fact(t, l, "status", w(PageWords::Status), w(status)));
    }
    let mut build = Group::new("build", facts);
    if let Some(note) = note {
        build = build.note(note);
    }
    let store = action(
        t,
        "open-store",
        w(PageWords::OpenStore),
        t.kit.c.text_accent,
        press(send, SettingsIntent::OpenStore),
    );
    vec![
        build.draw(t),
        Group::new("store", vec![store])
            .note(PageWords::UpdatesNote.say(l, &[("device", device)]))
            .draw(t),
    ]
}

pub(super) fn updates<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    held(t, state, &state.update, send, |update| {
        update_groups(t, state, update, send)
    })
}

pub(super) fn about<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    held(t, state, &state.about, send, |about| {
        let facts = vec![
            fact(t, l, "version", w(PageWords::Version), &about.version),
            fact(t, l, "build", w(PageWords::Build), &about.build),
            fact(t, l, "core", w(PageWords::Core), &about.core),
        ];
        let accent = t.kit.c.text_accent;
        let copy_words = if state.copied {
            PageWords::Copied
        } else {
            PageWords::CopyDiagnostics
        };
        let copy = action(
            t,
            "copy-diagnostics",
            w(copy_words),
            accent,
            press(send, SettingsIntent::CopyDiagnostics),
        );
        let licences = action(
            t,
            "licences",
            w(PageWords::Licences),
            accent,
            press(send, SettingsIntent::OpenLicences),
        );
        vec![
            Group::new("build", facts).draw(t),
            Group::new("diagnostics", vec![copy])
                .note(w(PageWords::CopyNote))
                .draw(t),
            Group::new("licences", vec![licences]).draw(t),
        ]
    })
}
