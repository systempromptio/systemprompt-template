//! Where a kept artifact lands in the Drive: Artifacts, then the project,
//! then the conversation, each folder found by its exact name or made.

use super::broker::Refusal;
use super::seam::KeptSeam;

pub(crate) const ROOT: &str = "Artifacts";
const MAX_NAME: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeepPlace {
    pub project: String,
    pub conversation: String,
    pub context: Option<String>,
}

#[must_use]
pub(crate) fn clean(name: &str) -> String {
    let swapped: String = name
        .trim()
        .chars()
        .map(|c| if matches!(c, '/' | '\\') { '-' } else { c })
        .take(MAX_NAME)
        .collect();
    swapped.trim().to_owned()
}

async fn level(seam: &dyn KeptSeam, parent: Option<String>, name: &str) -> Result<String, Refusal> {
    let found = seam.folders(parent.clone()).await?;
    if let Some((id, _)) = found.into_iter().find(|(_, n)| n == name) {
        return Ok(id);
    }
    seam.create_folder(name.to_owned(), parent).await
}

pub(crate) async fn folder(seam: &dyn KeptSeam, place: &KeepPlace) -> Result<String, Refusal> {
    let root = level(seam, None, ROOT).await?;
    let project = level(seam, Some(root), &clean(&place.project)).await?;
    level(seam, Some(project), &clean(&place.conversation)).await
}
