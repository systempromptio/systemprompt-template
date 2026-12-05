//! The checks a kept artifact passes before it is written or after it is read.

use std::collections::BTreeSet;

use crate::binding::Projection;
use crate::body::Body;
use crate::error::{Invalid, WireError};
use crate::{FORMAT, KeptArtifact};

pub fn validate(a: &KeptArtifact) -> Result<(), WireError> {
    if a.format != FORMAT {
        return Err(WireError::WrongFormat(a.format.clone()));
    }
    if let Body::Dashboard { blocks } = &a.body
        && let Some(block) = blocks
            .iter()
            .position(|b| matches!(b.body, Body::Dashboard { .. }))
    {
        return Err(WireError::Nested { block });
    }
    let mut found = Vec::new();
    body(&a.body, "body", &mut found);
    let mut ids = BTreeSet::new();
    for (index, action) in a.actions.iter().enumerate() {
        if action.id.trim().is_empty() {
            found.push(Invalid::new(format!("actions[{index}]"), "empty id"));
        } else if !ids.insert(action.id.as_str()) {
            found.push(Invalid::new(
                format!("actions[{index}]"),
                format!("duplicate id {}", action.id),
            ));
        }
    }
    if let Some(binding) = &a.binding {
        if binding.server.trim().is_empty() || binding.tool.trim().is_empty() {
            found.push(Invalid::new("binding", "names no server or tool"));
        }
        projection(&binding.projection, &a.body, &mut found);
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(WireError::Invalid(found))
    }
}

fn body(body: &Body, at: &str, found: &mut Vec<Invalid>) {
    match body {
        Body::Table { columns, rows } => {
            let mut keys = BTreeSet::new();
            for column in columns {
                if !keys.insert(column.key.as_str()) {
                    found.push(Invalid::new(at, format!("duplicate column {}", column.key)));
                }
            }
            for (index, row) in rows.iter().enumerate() {
                if row.len() != columns.len() {
                    found.push(Invalid::new(
                        format!("{at}.rows[{index}]"),
                        format!("{} cells for {} columns", row.len(), columns.len()),
                    ));
                }
            }
        },
        Body::Dashboard { blocks } => {
            for (index, block) in blocks.iter().enumerate() {
                body_nested(&block.body, &format!("{at}.blocks[{index}]"), found);
            }
        },
        _ => {},
    }
}

fn body_nested(inner: &Body, at: &str, found: &mut Vec<Invalid>) {
    if matches!(inner, Body::Dashboard { .. }) {
        found.push(Invalid::new(at, "a dashboard inside a dashboard"));
    } else {
        body(inner, at, found);
    }
}

fn projection(projection: &Projection, body: &Body, found: &mut Vec<Invalid>) {
    if projection.target() != body.kind_name() {
        found.push(Invalid::new(
            "binding.projection",
            format!(
                "projects into {} but the body is {}",
                projection.target(),
                body.kind_name()
            ),
        ));
    }
    if let Projection::Table { columns, .. } = projection {
        let mut keys = BTreeSet::new();
        for pick in columns {
            if !keys.insert(pick.key.as_str()) {
                found.push(Invalid::new(
                    "binding.projection",
                    format!("duplicate column {}", pick.key),
                ));
            }
        }
    }
}
