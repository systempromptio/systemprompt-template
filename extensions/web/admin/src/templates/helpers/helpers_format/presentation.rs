//! Presentation helpers: JSON rendering, asset versioning, governance color
//! mapping, and value fallbacks.

use handlebars::{Context, Handlebars, Helper, HelperDef, HelperResult, Output, RenderContext};

#[derive(Debug, Clone, Copy)]
pub(crate) struct JsonHelper;
impl HelperDef for JsonHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let val = h
            .param(0)
            // JSON: required by the handlebars HelperDef trait contract
            .map_or(serde_json::Value::Null, |v| v.value().clone());
        let json_str = serde_json::to_string_pretty(&val).unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to serialize value to JSON for template helper");
            "null".to_owned()
        });
        let escaped = json_str
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        out.write(&escaped)?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CssVersionHelper {
    version: String,
}

#[derive(serde::Deserialize)]
struct CssManifest {
    version: String,
}

impl CssVersionHelper {
    pub(crate) fn from_manifest(path: &std::path::Path) -> Self {
        let version = std::fs::read_to_string(path)
            .map_err(|error| tracing::debug!(%error, path = %path.display(), "No CSS manifest; css_version renders 0"))
            .ok()
            .and_then(|s| {
                serde_json::from_str::<CssManifest>(&s)
                    .map_err(|error| tracing::warn!(%error, path = %path.display(), "Unreadable CSS manifest; css_version renders 0"))
                    .ok()
            })
            .map_or_else(|| "0".to_owned(), |m| m.version);
        Self { version }
    }
}

impl HelperDef for CssVersionHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        out.write(&self.version)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct GovernanceColorHelper;
impl HelperDef for GovernanceColorHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let decision = h
            .param(0)
            .and_then(|v| v.value().as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let color = match decision.as_str() {
            "allow" | "pass" | "ok" => "success",
            "flag" | "warn" | "warning" | "review" => "warning",
            "deny" | "block" | "denied" | "fail" | "error" => "danger",
            _ => "neutral",
        };
        out.write(color)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DefaultHelper;
impl HelperDef for DefaultHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let val = h.param(0).map(handlebars::PathAndJson::value);
        let fallback = h.param(1).and_then(|v| v.value().as_str()).unwrap_or("");
        // JSON: required by the handlebars HelperDef trait contract
        let is_truthy = match val {
            Some(serde_json::Value::Null) | None => false,
            Some(serde_json::Value::String(s)) => !s.is_empty(),
            Some(serde_json::Value::Bool(b)) => *b,
            _ => true,
        };
        if is_truthy {
            if let Some(v) = val {
                match v {
                    serde_json::Value::String(s) => out.write(s)?,
                    other => out.write(&other.to_string())?,
                }
            }
        } else {
            out.write(fallback)?;
        }
        Ok(())
    }
}
