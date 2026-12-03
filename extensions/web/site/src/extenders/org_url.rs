//! Injects the deployment's canonical organisation URL into template context.

use async_trait::async_trait;
// JSON: template context crosses the extender trait as a Value.
use serde_json::Value;
use systemprompt::template_provider::{ExtenderContext, TemplateDataExtender};

#[derive(Debug, Clone)]
pub struct OrgUrlExtender {
    org_url: String,
}

impl OrgUrlExtender {
    #[must_use]
    pub fn new(api_external_url: &str) -> Self {
        Self {
            org_url: api_external_url.trim_end_matches('/').to_owned(),
        }
    }
}

#[async_trait]
impl TemplateDataExtender for OrgUrlExtender {
    fn extender_id(&self) -> &'static str {
        "org-url"
    }

    fn applies_to(&self) -> Vec<String> {
        vec![]
    }

    fn priority(&self) -> u32 {
        10
    }

    async fn extend(
        &self,
        _ctx: &ExtenderContext<'_>,
        // JSON: required by trait contract
        data: &mut Value,
    ) -> Result<(), systemprompt::traits::ProviderError> {
        let org_url = &self.org_url;
        let default_image = format!("{org_url}/files/images/logo.png");
        let org_logo = format!("{org_url}/files/images/logo.svg");

        if let Some(obj) = data.as_object_mut() {
            obj.insert("ORG_URL".to_owned(), Value::String(org_url.clone()));
            obj.insert("ORG_LOGO".to_owned(), Value::String(org_logo));
            obj.insert("DEFAULT_IMAGE".to_owned(), Value::String(default_image));
        }

        Ok(())
    }
}
