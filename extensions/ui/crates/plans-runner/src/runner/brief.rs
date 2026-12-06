//! What a phase session is told: the phase, where its result goes, the
//! answers its decisions got and the skills it may load. These are prompts
//! to a model, not text a person reads.

use std::path::Path;

use systemprompt_device_members::routines::plans::Executor;

use crate::decisions::answers_for;
use crate::machine::COMPLETE;
use crate::skills::{Roots, brief as skills_brief, list as skills_list};
use crate::store::{PHASES, Phase, Plan, RESULT_FILE};

pub const REVISE: &str = "Rewrite this plan as the person asks below. Edit plan.md and the phase files in this folder; do not run any phase. End when the plan says what the person asked for.";

pub const fn model_of(executor: Executor) -> Option<&'static str> {
    match executor {
        Executor::Haiku => Some("haiku"),
        Executor::Sonnet => Some("sonnet"),
        Executor::Opus => Some("opus"),
        Executor::Here | Executor::Person => None,
    }
}

pub fn phase_brief(plan: &Plan, phase: &Phase, project: &Path, extra: Option<&str>) -> String {
    let result = plan.dir.join(PHASES).join(&phase.id).join(RESULT_FILE);
    let mut text = format!(
        "You carry out one phase of the plan \"{}\" in {}.\n\n<plan>\n{}\n</plan>\n\n<phase id=\"{}\">\n{}\n</phase>\n\nWrite what you did and what shows it is done to {}. End your last message with the line {COMPLETE} when the whole phase is done; without it the phase is not finished.",
        plan.front.title,
        project.display(),
        plan.body.trim(),
        phase.id,
        phase.body.trim(),
        result.display(),
    );
    let answers = answers_for(plan, &phase.id);
    if !answers.is_empty() {
        text.push_str(&format!("\n\nDecisions of this phase:\n{answers}"));
    }
    let skills = skills_list(project, &Roots::default());
    if !skills.is_empty() {
        text.push_str(&format!(
            "\n\nSkills you may load:\n{}",
            skills_brief(&skills)
        ));
    }
    if let Some(extra) = extra {
        text = format!("{extra}\n\n{text}");
    }
    text
}

pub(crate) fn title(plan: &Plan, phase: &str) -> String {
    format!("{}/{phase}", plan.front.id)
}
