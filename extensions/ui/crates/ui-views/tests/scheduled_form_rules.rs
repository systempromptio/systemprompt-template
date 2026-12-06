// The routine form's rules, ported from DynWork's form and schedule tests:
// presets written as cron and read back, a cron judged field by field, the
// next runs in the chosen zone, validation as the schema defines it, and
// the dirty, saving and discard states.

use chrono::{NaiveDate, TimeZone, Utc};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::form::{
    CloudFarm, CronFault, FormChoices, FormLocation, FormProblem, IntervalUnit, IoRow, PresetRead,
    RoutineDraft, RoutineForm, RoutineFormField, RoutineFormIntent as I, RoutineFormRequest,
    RoutineTrigger, RoutineWhen, cadence_cron, clock, cron_fault, on_the_hour, preset_cron,
    preset_of, problems, upcoming, zone_names,
};

use crate::scheduled_form_support::{choices, fresh, now};

fn base() -> PresetRead {
    PresetRead {
        trigger: RoutineTrigger::Manual,
        time: "09:07".to_owned(),
        days: [false; 7],
        day: 1,
        every: 0,
        unit: IntervalUnit::Minutes,
    }
}

fn ready() -> RoutineForm {
    let mut form = fresh();
    form.name = TextEdit::new("Weekly summary");
    form.prompt = TextEdit::new("Summarise the tickets.");
    form
}

#[test]
fn a_cron_is_judged_field_by_field() {
    assert_eq!(cron_fault("0 9 * * 1-5"), None);
    assert_eq!(cron_fault("0 9 * *"), Some(CronFault::Count));
    assert_eq!(cron_fault("60 9 * * *"), Some(CronFault::Minute));
    assert_eq!(cron_fault("0 24 * * *"), Some(CronFault::Hour));
    assert_eq!(cron_fault("0 9 32 * *"), Some(CronFault::Day));
    assert_eq!(cron_fault("0 9 * 13 *"), Some(CronFault::Month));
    assert_eq!(cron_fault("0 9 * * 8"), Some(CronFault::Weekday));
    assert_eq!(cron_fault("0 9 30 2 *"), Some(CronFault::Never));
    assert!(on_the_hour("0 9 * * *"));
    assert!(!on_the_hour("7 9 * * *"));
}

#[test]
fn presets_write_cron_and_read_it_back() {
    let at = |trigger| PresetRead { trigger, ..base() };
    assert_eq!(
        preset_cron(&at(RoutineTrigger::Daily)).as_deref(),
        Some("7 9 * * *")
    );
    assert_eq!(
        preset_cron(&at(RoutineTrigger::Weekdays)).as_deref(),
        Some("7 9 * * 1-5")
    );
    let weekly = PresetRead {
        days: [false, true, false, true, false, true, false],
        ..at(RoutineTrigger::Weekly)
    };
    assert_eq!(preset_cron(&weekly).as_deref(), Some("7 9 * * 1,3,5"));
    assert_eq!(preset_cron(&at(RoutineTrigger::Weekly)), None);
    let monthly = PresetRead {
        day: 15,
        ..at(RoutineTrigger::Monthly)
    };
    assert_eq!(preset_cron(&monthly).as_deref(), Some("7 9 15 * *"));
    for cron in ["7 9 * * *", "7 9 * * 1-5", "7 9 * * 1,3,5", "7 9 15 * *"] {
        let read = preset_of(cron, &base());
        assert_eq!(preset_cron(&read).as_deref(), Some(cron), "{cron}");
    }
    assert_eq!(
        preset_of("*/15 * * * *", &base()).trigger,
        RoutineTrigger::Interval
    );
    assert_eq!(preset_of("0 */2 * * *", &base()).unit, IntervalUnit::Hours);
    assert_eq!(
        preset_of("0 9 1-7 * 1", &base()).trigger,
        RoutineTrigger::Cron
    );
    assert_eq!(
        cadence_cron(15, IntervalUnit::Minutes).as_deref(),
        Some("*/15 * * * *")
    );
    assert_eq!(
        cadence_cron(1, IntervalUnit::Hours).as_deref(),
        Some("0 * * * *")
    );
    assert_eq!(cadence_cron(60, IntervalUnit::Minutes), None);
    assert_eq!(clock("09:07"), Some((9, 7)));
    assert_eq!(clock("24:00"), None);
    assert_eq!(clock("9:7"), None);
}

#[test]
fn the_next_five_runs_read_in_the_chosen_zone() {
    let from = Utc
        .with_ymd_and_hms(2026, 12, 2, 7, 30, 0)
        .single()
        .unwrap_or_default();
    let runs = upcoming("0 9 * * *", "Europe/Amsterdam", from, 5);
    assert_eq!(runs.len(), 5);
    let first = NaiveDate::from_ymd_opt(2026, 12, 2).and_then(|d| d.and_hms_opt(9, 0, 0));
    assert_eq!(runs.first().copied(), first);
    let tokyo = upcoming("0 9 * * *", "Asia/Tokyo", from, 1);
    let next_day = NaiveDate::from_ymd_opt(2026, 12, 3).and_then(|d| d.and_hms_opt(9, 0, 0));
    assert_eq!(tokyo.first().copied(), next_day);
    assert_eq!(upcoming("0 9 30 2 *", "UTC", from, 5).len(), 0);
    assert_eq!(upcoming("0 9 * * *", "Nowhere/City", from, 5).len(), 0);
    assert!(zone_names().contains(&"Europe/Amsterdam"));
    assert!(zone_names().contains(&"UTC"));
}

#[test]
fn a_new_form_needs_a_name_and_instructions() {
    let mut form = fresh();
    let found: Vec<RoutineFormField> = problems(&form).into_iter().map(|(f, _)| f).collect();
    assert_eq!(
        found,
        vec![RoutineFormField::Name, RoutineFormField::Prompt]
    );
    assert_eq!(form.update(I::Save), None);
    assert!(form.attempted);
    form.choices.agent_required = true;
    assert!(
        problems(&form)
            .iter()
            .any(|(f, p)| *f == RoutineFormField::Agent && *p == FormProblem::AgentRequired)
    );
}

#[test]
fn the_schedule_says_what_keeps_it_from_running() {
    let mut form = ready();
    form.update(I::SetTrigger(RoutineTrigger::Weekly));
    form.days = [false; 7];
    assert!(problems(&form).contains(&(RoutineFormField::Schedule, FormProblem::Days)));
    form.update(I::ToggleDay(2));
    assert_eq!(problems(&form).len(), 0);
    form.update(I::SetTrigger(RoutineTrigger::Monthly));
    form.day = TextEdit::new("32");
    assert!(problems(&form).contains(&(RoutineFormField::Schedule, FormProblem::Day)));
    form.update(I::SetTrigger(RoutineTrigger::Cron));
    assert!(problems(&form).contains(&(RoutineFormField::Schedule, FormProblem::CronEmpty)));
    form.cron = TextEdit::new("0 25 * * *");
    assert!(problems(&form).contains(&(
        RoutineFormField::Schedule,
        FormProblem::Cron(CronFault::Hour)
    )));
    form.update(I::SetTrigger(RoutineTrigger::Interval));
    form.every = TextEdit::new("90");
    assert!(problems(&form).contains(&(RoutineFormField::Schedule, FormProblem::Interval)));
    form.update(I::SetZone("Nowhere/City".to_owned()));
    assert!(problems(&form).contains(&(RoutineFormField::Schedule, FormProblem::Zone)));
}

#[test]
fn a_one_time_routine_cannot_be_in_the_past() {
    let mut form = ready();
    form.update(I::SetTrigger(RoutineTrigger::Once));
    form.update(I::SetZone("UTC".to_owned()));
    form.once.wall = now().naive_utc();
    assert!(problems(&form).contains(&(RoutineFormField::Once, FormProblem::OncePast)));
    form.once.wall = (now() + chrono::TimeDelta::hours(2)).naive_utc();
    assert_eq!(problems(&form).len(), 0);
}

#[test]
fn the_cloud_rows_and_credentials_are_checked() {
    let mut form = ready();
    form.choices.cloud = CloudFarm::Unavailable {
        reason: "No farm".to_owned(),
    };
    form.update(I::SetLocation(FormLocation::Cloud));
    assert!(problems(&form).contains(&(RoutineFormField::Location, FormProblem::CloudUnavailable)));
    form.update(I::SetLocation(FormLocation::Local));
    form.inputs = vec![IoRow::of("REPO", "a"), IoRow::of("REPO", "b")];
    assert!(problems(&form).contains(&(
        RoutineFormField::Inputs,
        FormProblem::RowsRepeated(vec!["REPO".to_owned()])
    )));
    form.inputs = vec![IoRow::of("", "value")];
    assert!(problems(&form).contains(&(RoutineFormField::Inputs, FormProblem::RowNameMissing)));
    form.inputs.clear();
    form.update(I::ToggleCredential(1));
    assert!(problems(&form).contains(&(
        RoutineFormField::Credentials,
        FormProblem::CredentialsStale(vec!["old-mcp".to_owned()])
    )));
}

#[test]
fn a_save_hands_the_host_the_routine_and_waits() {
    let mut form = ready();
    form.update(I::SetTrigger(RoutineTrigger::Weekdays));
    form.update(I::PickAgent(Some("writer".to_owned())));
    form.update(I::ToggleCredential(0));
    form.update(I::AddOutput);
    form.outputs[0].name = TextEdit::new("report");
    let Some(RoutineFormRequest::Save(draft)) = form.update(I::Save) else {
        panic!("a valid form saves");
    };
    assert!(form.saving);
    assert_eq!(draft.agent.as_deref(), Some("writer"));
    assert_eq!(draft.credentials, vec!["github".to_owned()]);
    assert_eq!(draft.outputs, vec!["report".to_owned()]);
    assert_eq!(
        draft.when,
        RoutineWhen::Cron {
            cron: "7 9 * * 1-5".to_owned(),
            zone: "Europe/Amsterdam".to_owned()
        }
    );
    assert_eq!(form.update(I::Cancel), None);
    form.finish_save(Some("Quota reached".to_owned()));
    assert_eq!(form.fault.as_deref(), Some("Quota reached"));
    form.update(I::Save);
    form.finish_save(None);
    assert!(!form.dirty());
}

#[test]
fn closing_a_changed_form_asks_first() {
    let mut form = fresh();
    assert_eq!(form.update(I::Cancel), Some(RoutineFormRequest::Close));
    form.name = TextEdit::new("Changed");
    assert!(form.dirty());
    assert_eq!(form.update(I::Cancel), None);
    assert!(form.discard_open);
    form.update(I::KeepEditing);
    assert!(!form.discard_open);
    form.update(I::Cancel);
    assert_eq!(
        form.update(I::ConfirmDiscard),
        Some(RoutineFormRequest::Close)
    );
}

#[test]
fn an_edit_reads_the_routine_back_field_for_field() {
    let draft = RoutineDraft {
        name: "Digest".to_owned(),
        prompt: "Write the digest.".to_owned(),
        agent: Some("developer".to_owned()),
        model: Some("claude-haiku".to_owned()),
        when: RoutineWhen::Cron {
            cron: "30 7 * * 1,3".to_owned(),
            zone: "Asia/Tokyo".to_owned(),
        },
        location: FormLocation::Cloud,
        inputs: vec![("REPO".to_owned(), "x".to_owned())],
        outputs: vec!["digest".to_owned()],
        credentials: vec!["github".to_owned()],
        enabled: false,
        options: systemprompt_ui_views::scheduled::form::DraftOptions::default(),
    };
    let form = RoutineForm::edit(&draft, choices(), "UTC", now());
    assert_eq!(form.trigger, RoutineTrigger::Weekly);
    assert_eq!(form.time.text, "07:30");
    assert_eq!(form.zone, "Asia/Tokyo");
    assert_eq!(form.agent.as_deref(), Some("developer"));
    assert_eq!(form.model.as_deref(), Some("claude-haiku"));
    assert!(!form.dirty());
    assert_eq!(form.draft(), draft);
}

#[test]
fn an_edit_keeps_an_agent_and_model_the_host_does_not_list() {
    let draft = RoutineDraft {
        name: "Digest".to_owned(),
        prompt: "Write the digest.".to_owned(),
        agent: Some("researcher".to_owned()),
        model: Some("retired-model".to_owned()),
        enabled: true,
        ..RoutineDraft::default()
    };
    let unlisted = FormChoices {
        agents: Vec::new(),
        models: Vec::new(),
        ..choices()
    };
    let mut form = RoutineForm::edit(&draft, unlisted, "UTC", now());
    assert!(!form.dirty());
    form.name = TextEdit::new("Digest, renamed");
    let Some(RoutineFormRequest::Save(saved)) = form.update(I::Save) else {
        panic!("a valid form saves");
    };
    assert_eq!(saved.agent.as_deref(), Some("researcher"));
    assert_eq!(saved.model.as_deref(), Some("retired-model"));
}

#[test]
fn a_new_one_time_routine_starts_now_in_the_wall_clock_of_its_zone() {
    for zone in ["Australia/Sydney", "America/Los_Angeles"] {
        let mut form = RoutineForm::create(choices(), zone, now(), 0);
        form.update(I::SetTrigger(RoutineTrigger::Once));
        assert_eq!(
            form.draft().when,
            RoutineWhen::Once {
                at: now(),
                zone: zone.to_owned()
            },
            "{zone}"
        );
    }
}
