//! Whether a `rules.yaml` document is well formed: every entity block
//! qualified, justified, banded, owned only by a bundle and free of a subject
//! both allowed and denied.

use systemprompt::governance::authz::rules_file::GLOB_KINDS;

use super::rules_yaml_types::{
    BandSpec, EntityDecl, EntityRef, GLOB_ONLY_KINDS, RulesDoc, RulesDocError,
};

impl EntityDecl {
    fn validate(&self) -> Result<(), RulesDocError> {
        let entity: EntityRef = self.entity.parse()?;
        if self.why.trim().is_empty() {
            return Err(RulesDocError::NoWhy(entity));
        }
        check_glob_shape(&entity)?;
        if self.allow.is_empty() && self.deny.is_empty() {
            return Err(RulesDocError::NoBands(entity));
        }
        self.check_owner(&entity)?;
        if let Some((band, subject)) = self.first_conflict() {
            return Err(RulesDocError::Conflict {
                entity,
                band,
                subject: subject.to_owned(),
            });
        }
        self.check_band_subjects(&entity)
    }

    fn check_owner(&self, entity: &EntityRef) -> Result<(), RulesDocError> {
        let Some(owner) = self.owner.as_deref() else {
            return Ok(());
        };
        let names_a_bundle = self
            .owner_bundle()
            .is_some_and(|name| !name.trim().is_empty());
        if !names_a_bundle {
            return Err(RulesDocError::Owner {
                entity: entity.clone(),
                owner: owner.to_owned(),
            });
        }
        if entity.is_glob() {
            return Err(RulesDocError::GlobOwner(entity.clone()));
        }
        Ok(())
    }

    fn first_conflict(&self) -> Option<(&'static str, &str)> {
        let denied = self.deny.bands();
        self.allow.bands().into_iter().find_map(|(band, allowed)| {
            let (_, denied) = denied.iter().find(|(b, _)| *b == band)?;
            allowed
                .values()
                .iter()
                .find(|v| denied.values().contains(v))
                .map(|v| (band, v.as_str()))
        })
    }

    fn check_band_subjects(&self, entity: &EntityRef) -> Result<(), RulesDocError> {
        let bands = self.allow.bands().into_iter().chain(self.deny.bands());
        for (band, spec) in bands {
            if let Some(problem) = subject_problem(spec) {
                return Err(RulesDocError::Subjects {
                    entity: entity.clone(),
                    band,
                    problem,
                });
            }
        }
        Ok(())
    }
}

fn check_glob_shape(entity: &EntityRef) -> Result<(), RulesDocError> {
    if entity.is_glob() && !GLOB_KINDS.contains(&entity.kind) {
        return Err(RulesDocError::GlobKind(entity.clone()));
    }
    if !entity.is_glob() && GLOB_ONLY_KINDS.contains(&entity.kind) {
        return Err(RulesDocError::GeneratedId {
            entity: entity.clone(),
            kind: entity.kind.as_str(),
        });
    }
    Ok(())
}

fn subject_problem(spec: &BandSpec) -> Option<&'static str> {
    let values = spec.values();
    if values.is_empty() {
        Some("names no subjects")
    } else if values.iter().any(|v| v.trim().is_empty()) {
        Some("contains a blank subject")
    } else {
        None
    }
}

impl RulesDoc {
    pub fn validate(&self) -> Result<(), RulesDocError> {
        self.entities.iter().try_for_each(EntityDecl::validate)
    }
}
