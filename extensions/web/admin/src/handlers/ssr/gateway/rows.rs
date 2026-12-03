//! Shapes the gateway route table: provider surfaces, declared and
//! resolved-only rows, and the KPI strip above them.

use super::models::matrix_url;
use super::view::{GatewayKpiView, GatewayRouteRow, ProviderOptionView, ResolvedOnlyRow};
use crate::repositories::config::gateway::{RouteLabels, derive_route_label, matched_text};
use crate::types::{GatewayConfigView, GatewayRouteView};

fn yaml_summary<T: serde::Serialize>(value: Option<&T>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    serde_yaml::to_string(value)
        .inspect_err(|e| tracing::warn!(error = %e, "gateway: yaml render failed"))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "---")
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) struct Surfaces {
    pub(super) providers: Vec<ProviderOptionView>,
}

impl Surfaces {
    pub(super) fn surface_of(&self, provider: &str) -> (String, &'static str) {
        match self.providers.iter().find(|p| p.name == provider) {
            None => ("unknown".to_owned(), "err"),
            Some(p) if p.advertised => (p.surface.clone(), "ok"),
            Some(p) => (p.surface.clone(), "warn"),
        }
    }
}

pub(super) fn load_surfaces(labels: &RouteLabels) -> Surfaces {
    let providers = labels
        .providers
        .iter()
        .map(|p| ProviderOptionView {
            name: p.id.clone(),
            label: p.label.clone(),
            surface: p.surface.clone(),
            model_count: p.model_count,
            advertised: p.advertised,
        })
        .collect();
    Surfaces { providers }
}

pub(super) fn route_rows(
    config: &GatewayConfigView,
    surfaces: &Surfaces,
    grants: &std::collections::HashMap<String, i64>,
    dispatchable: &[String],
    labels: &RouteLabels,
) -> Vec<GatewayRouteRow> {
    let last = config.routes.len().saturating_sub(1);
    config
        .routes
        .iter()
        .enumerate()
        .map(|(index, route)| {
            let provider = route
                .deployments
                .first()
                .map(|d| d.endpoint().provider.as_str().to_owned())
                .unwrap_or_default();
            let (surface, surface_tone) = if provider.is_empty() {
                ("catalog".to_owned(), "ok")
            } else {
                surfaces.surface_of(&provider)
            };
            // Why: the table reads the DB rows, which a console save updates
            // at once; the label resolver reads the booted services and lags
            // a restart behind. A label on the row wins so an edit shows.
            let provider_label = labels
                .find_provider(&provider)
                .map_or_else(|| provider.clone(), |p| p.label.clone());
            let models = matched_text(route);
            let label = route
                .label
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map_or_else(
                    || derive_route_label(&models, &provider_label),
                    str::to_owned,
                );
            let id = route.id.as_str().to_owned();
            GatewayRouteRow {
                index,
                surface,
                surface_tone,
                name: route.label.clone().unwrap_or_default(),
                description: route.description.clone().unwrap_or_default(),
                label,
                provider_label,
                deployments: deployments_text(route),
                strategy: if route.strategy.is_ordered() {
                    String::new()
                } else {
                    yaml_summary(Some(&route.strategy))
                },
                context_fallbacks: route
                    .context_fallbacks
                    .iter()
                    .map(|m| m.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                requires: yaml_summary(route.requires.as_ref()),
                when: yaml_summary(route.when.as_ref()),
                route_json: serde_json::to_string(route)
                    .inspect_err(|e| tracing::warn!(error = %e, "gateway: route render failed"))
                    .unwrap_or_default(),
                grants: grants.get(&id).copied().unwrap_or(0),
                dispatchable: dispatchable.contains(&id),
                is_first: index == 0,
                is_last: index == last,
                matrix_url: matrix_url(&id),
                id,
                models,
                provider,
            }
        })
        .collect()
}

fn deployments_text(route: &GatewayRouteView) -> String {
    route
        .deployments
        .iter()
        .map(|d| match d.weight() {
            Some(weight) => format!("{}={weight}", d.endpoint()),
            None => d.endpoint().to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn resolved_only(
    declared: &[GatewayRouteRow],
    resolved: &[GatewayRouteView],
    labels: &RouteLabels,
) -> Vec<ResolvedOnlyRow> {
    resolved
        .iter()
        .filter(|r| !declared.iter().any(|d| d.id == r.id.as_str()))
        .map(|r| ResolvedOnlyRow {
            matrix_url: matrix_url(r.id.as_str()),
            label: labels.label_of(r.id.as_str()),
            id: r.id.as_str().to_owned(),
            models: matched_text(r),
            deployments: deployments_text(r),
        })
        .collect()
}

pub(super) fn kpis(
    config: &GatewayConfigView,
    rows: &[GatewayRouteRow],
    resolved_extra: usize,
    surfaces: &Surfaces,
) -> Vec<GatewayKpiView> {
    let backend = rows.iter().filter(|r| r.surface == "backend").count();
    let unknown = rows.iter().filter(|r| r.surface == "unknown").count();
    let grants: i64 = rows.iter().map(|r| r.grants).sum();
    let governed = rows.iter().filter(|r| !r.requires.is_empty()).count();
    vec![
        GatewayKpiView {
            label: "Gateway",
            value: if config.enabled { "On" } else { "Off" }.to_owned(),
            note: format!("{} on {}", config.auth_scheme, config.inference_path_prefix),
            tone: if config.enabled { "ok" } else { "warn" },
        },
        GatewayKpiView {
            label: "Routes declared",
            value: rows.len().to_string(),
            note: format!("{resolved_extra} resolved but not in the file"),
            tone: "",
        },
        GatewayKpiView {
            label: "Providers",
            value: surfaces.providers.len().to_string(),
            note: format!("{backend} routes on a backend-only provider"),
            tone: "",
        },
        GatewayKpiView {
            label: "Unknown provider",
            value: unknown.to_string(),
            note: "routes pinning a provider the catalog lacks".to_owned(),
            tone: if unknown > 0 { "err" } else { "ok" },
        },
        GatewayKpiView {
            label: "Governed routes",
            value: governed.to_string(),
            note: "carry a requires: classification".to_owned(),
            tone: "",
        },
        GatewayKpiView {
            label: "Route grants",
            value: grants.to_string(),
            note: "access-control rules on routes".to_owned(),
            tone: "",
        },
    ]
}
