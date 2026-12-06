//! The approval of an artifact's action as a bottom sheet: what it runs, on
//! which connector, with the exact input the phone will send, then Deny and
//! Allow, Deny first and focused. There is no default answer: the sheet and
//! Allow swallow Return, so only a tap allows; a pull down or back denies.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, Tx, col, row};
use systemprompt_ui_components::typography::{TextRole, role};
use systemprompt_ui_views::docks::{
    PendingArtifactAction, artifact_action_allow_key, artifact_action_deny_key,
};

use super::super::Ctx;
use super::super::words::ShellWords as Shell;
use super::Sheet;
use crate::state::PhoneState;
use crate::state::artifact_words::ArtifactPhoneSay as W;

pub const ARTIFACT_SHEET_KEY: &str = "artifact-action";
pub const ARTIFACT_SHEET_MIC_KEY: &str = "artifact-action-mic";
const INPUT_LINES: usize = 8;

fn deny(s: &mut PhoneState) {
    s.decide_artifact_action(false);
}

fn allow(s: &mut PhoneState) {
    s.decide_artifact_action(true);
}

fn listen(s: &mut PhoneState) {
    if s.listening {
        s.stop_dictation();
    } else {
        s.start_dictation();
    }
}

const fn returns(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Enter)
}

fn caption(c: &Ctx<'_>, key: String, words: String) -> El {
    role(c.t, c.size, TextRole::Caption, words)
        .key(key)
        .color(c.t.phone.text_secondary)
        .wrap()
}

fn facts(c: &Ctx<'_>, a: &PendingArtifactAction) -> El {
    let p = &c.t.phone;
    let mut facts = col()
        .key(format!("{ARTIFACT_SHEET_KEY}-facts"))
        .role("group")
        .w_full()
        .gap(c.t.layout.space.xxs)
        .child(role(c.t, c.size, TextRole::Body, a.artifact_title.clone()).color(p.text_strong))
        .child(
            role(c.t, c.size, TextRole::Body, a.label.clone())
                .color(p.text)
                .wrap(),
        )
        .child(caption(
            c,
            format!("{ARTIFACT_SHEET_KEY}-server"),
            a.server_name.clone(),
        ))
        .child(caption(
            c,
            format!("{ARTIFACT_SHEET_KEY}-tool"),
            a.tool.clone(),
        ));
    for (i, (name, value)) in a.summary.iter().enumerate() {
        let line = format!("{name}: {value}");
        facts = facts.child(caption(c, format!("{ARTIFACT_SHEET_KEY}-fact-{i}"), line));
    }
    let input = a
        .input
        .lines()
        .take(INPUT_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    facts = facts.child(caption(c, format!("{ARTIFACT_SHEET_KEY}-input"), input));
    if let Some(refused) = &a.refused {
        facts = facts.child(
            caption(c, format!("{ARTIFACT_SHEET_KEY}-refused"), refused.clone())
                .role("alert")
                .live_region(LiveRegion::Assertive),
        );
    }
    facts
}

fn answers(c: &Ctx<'_>, s: &PhoneState, a: &PendingArtifactAction) -> El {
    let hit = c.size.hit_target(c.t);
    let no = ButtonProps::new(artifact_action_deny_key(&a.call), W::Deny.text(s.locale))
        .kind(ButtonKind::Secondary)
        .disabled(a.sending)
        .view(c.t, deny)
        .min_h(hit)
        .autofocus();
    let yes = ButtonProps::new(artifact_action_allow_key(&a.call), W::Allow.text(s.locale))
        .kind(ButtonKind::Primary)
        .disabled(a.sending)
        .busy(a.sending)
        .view(c.t, allow)
        .min_h(hit)
        .on_key(|_: &mut PhoneState, ev: &KeyEvent, _: &mut Tx| returns(ev));
    row()
        .key(format!("{ARTIFACT_SHEET_KEY}-answers"))
        .w_full()
        .gap(c.t.layout.space.sm)
        .center_y()
        .child(no)
        .child(yes)
}

pub(super) fn sheet(c: &Ctx<'_>, s: &PhoneState) -> Option<Sheet> {
    let a = s.artifacts.asking.as_ref()?;
    let body = col()
        .key(format!("{ARTIFACT_SHEET_KEY}-body"))
        .w_full()
        .gap(c.t.layout.space.sm)
        .child(caption(
            c,
            format!("{ARTIFACT_SHEET_KEY}-why"),
            W::SheetBody.text(s.locale).to_owned(),
        ))
        .child(facts(c, a))
        .child(answers(c, s, a))
        .on_key(|_: &mut PhoneState, ev: &KeyEvent, _: &mut Tx| returns(ev));
    let words = if s.listening {
        Shell::StopDictation
    } else {
        Shell::AnswerByVoice
    };
    let sheet = Sheet::new(ARTIFACT_SHEET_KEY, W::SheetTitle.text(s.locale), deny).child(body);
    Some(sheet.action(c, ARTIFACT_SHEET_MIC_KEY, words.text(s.locale), listen))
}
