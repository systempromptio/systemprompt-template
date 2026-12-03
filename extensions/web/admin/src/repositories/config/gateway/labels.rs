//! Human-facing labels for gateway routes and providers.
//!
//! A route id is generated (`slug + fnv1a6`) and a provider id is a key, so
//! neither reads well on a page. Every console surface that names a route —
//! the access-control rules, the audience grid, a person's matrix, the role
//! entitlements and the gateway page — resolves it here, so the same route
//! carries the same label everywhere. A declared `label` wins; otherwise the
//! label is derived from the route's models and the provider's display name,
//! and the generated id is demoted to a subtitle the page may still show.

use std::collections::HashMap;

use systemprompt::manifest::services::{GatewayRoute, ServicesView};
use systemprompt::manifest::services::catalog::{ResolvedCatalog, ResolvedProvider};
use systemprompt_web_shared::error::MarketplaceError;

use super::catalog::dispatchable_routes;

#[derive(Debug, Clone)]
pub struct RouteLabel {
    pub id: String,
    pub label: String,
    pub declared_name: bool,
    pub description: Option<String>,
    pub models: String,
    pub provider: String,
    pub provider_label: String,
    pub endpoint: String,
    pub surface: String,
    pub wire: String,
    pub fallback: Option<String>,
}

impl RouteLabel {
    // Why: One line under the label: what the route matches and where it goes.
    #[must_use]
    pub fn subtitle(&self) -> String {
        format!("{} → {}", self.models, self.provider_label)
    }
}

#[derive(Debug, Clone)]
pub struct ProviderLabel {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub endpoint: String,
    pub surface: String,
    pub wire: String,
    pub model_count: usize,
    pub advertised: bool,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RouteLabels {
    by_id: HashMap<String, RouteLabel>,
    pub routes: Vec<RouteLabel>,
    pub providers: Vec<ProviderLabel>,
}

impl RouteLabels {
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&RouteLabel> {
        self.by_id.get(id)
    }

    // Why: The label for a route id, or the id itself for one this catalog does
    // not know — never an empty string.
    #[must_use]
    pub fn label_of(&self, id: &str) -> String {
        self.find(id)
            .map_or_else(|| id.to_owned(), |l| l.label.clone())
    }

    #[must_use]
    pub fn find_provider(&self, id: &str) -> Option<&ProviderLabel> {
        self.providers.iter().find(|p| p.id == id)
    }
}

pub fn get_route_labels(services: &ServicesView) -> Result<RouteLabels, MarketplaceError> {
    let catalog = services.catalog.as_ref();
    let providers: Vec<ProviderLabel> = catalog
        .providers()
        .map(|provider| provider_label(catalog, provider))
        .collect();
    let routes: Vec<RouteLabel> = dispatchable_routes(services)?
        .into_iter()
        .map(|route| {
            let serving = serving_providers(catalog, &route);
            let primary = serving.first().cloned().unwrap_or_default();
            let entry = catalog.provider(&primary);
            let provider = providers.iter().find(|p| p.id == primary);
            let provider_label = derive_provider_label(&primary, entry);
            let models = matched_text(&route);
            let declared = route
                .label
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty());
            let fallback = (serving.len() > 1).then(|| {
                serving[1..]
                    .iter()
                    .map(|id| derive_provider_label(id, catalog.provider(id)))
                    .collect::<Vec<_>>()
                    .join(", then ")
            });
            RouteLabel {
                label: declared.map_or_else(
                    || derive_route_label(&models, &provider_label),
                    str::to_owned,
                ),
                declared_name: declared.is_some(),
                id: route.id.as_str().to_owned(),
                description: route.description,
                models,
                provider: primary,
                provider_label,
                endpoint: provider.map(|p| p.endpoint.clone()).unwrap_or_default(),
                surface: provider.map(|p| p.surface.clone()).unwrap_or_default(),
                wire: provider.map(|p| p.wire.clone()).unwrap_or_default(),
                fallback,
            }
        })
        .collect();
    let by_id = routes.iter().map(|r| (r.id.clone(), r.clone())).collect();
    Ok(RouteLabels {
        by_id,
        routes,
        providers,
    })
}

// Why: what a route matches, as one line: its globs, or the requested name
// an alias route answers to.
#[must_use]
pub fn matched_text(route: &GatewayRoute) -> String {
    route.alias.as_ref().map_or_else(
        || route.models.0.join(", "),
        |alias| format!("{} → {}", alias.requested, alias.model),
    )
}

// Why: the providers a route lands on, in failover order: its pinned
// deployments, else the catalog deployments of the first model it reaches.
fn serving_providers(catalog: &ResolvedCatalog, route: &GatewayRoute) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |id: &str| {
        if !out.iter().any(|p| p == id) {
            out.push(id.to_owned());
        }
    };
    if route.deployments.is_empty() {
        let model = route.alias.as_ref().map_or_else(
            || {
                catalog
                    .models()
                    .find(|m| route.matches_model(m.id.as_str()))
                    .map(|m| m.id.as_str().to_owned())
            },
            |alias| Some(alias.model.as_str().to_owned()),
        );
        if let Some(model) = model {
            for hop in catalog.deployments(&model) {
                push(hop.provider.as_str());
            }
        }
    } else {
        for deployment in &route.deployments {
            push(deployment.endpoint().provider.as_str());
        }
    }
    out
}

// Why: a provider is advertised when any model it serves is offered to a
// client family; one that only serves unadvertised models is a backend
// dispatch target. The first endpoint stands for the provider on the page.
fn provider_label(catalog: &ResolvedCatalog, entry: &ResolvedProvider) -> ProviderLabel {
    let id = entry.id.as_str();
    let endpoint = entry.endpoints.first().and_then(|endpoint| {
        catalog
            .endpoints()
            .find(|e| e.provider.as_str() == id && e.id == *endpoint)
    });
    let served: Vec<_> = catalog
        .models()
        .filter(|model| {
            catalog
                .deployments(model.id.as_str())
                .iter()
                .any(|hop| hop.provider.as_str() == id)
        })
        .collect();
    let advertised = served.iter().any(|model| model.is_advertised());
    ProviderLabel {
        id: id.to_owned(),
        label: derive_provider_label(id, Some(entry)),
        description: entry.description.clone(),
        endpoint: endpoint.map(|e| e.url.clone()).unwrap_or_default(),
        surface: if advertised { "client" } else { "backend" }.to_owned(),
        wire: endpoint.map(|e| e.wire.to_string()).unwrap_or_default(),
        model_count: served.len(),
        advertised,
        models: served
            .iter()
            .map(|model| model.id.as_str().to_owned())
            .collect(),
    }
}

// Why: The provider's display name, falling back to a known spelling of the id
// and then to the id title-cased.
#[must_use]
pub fn derive_provider_label(id: &str, entry: Option<&ResolvedProvider>) -> String {
    if let Some(name) = entry
        .and_then(|e| e.display_name.as_deref())
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        return name.to_owned();
    }
    match id {
        "anthropic" => "Anthropic".to_owned(),
        "openai" => "OpenAI".to_owned(),
        "openai-responses" => "OpenAI (Responses)".to_owned(),
        "gemini" => "Google Gemini".to_owned(),
        "vertex" => "Vertex AI".to_owned(),
        "vertex-maas" => "Vertex AI MaaS".to_owned(),
        "cerebras" => "Cerebras".to_owned(),
        other => title_case(other),
    }
}

// Why: A label for a route with no declared label: the model family its glob
// names, then the provider it reaches.
#[must_use]
pub fn derive_route_label(model_pattern: &str, provider_label: &str) -> String {
    let pattern = model_pattern.trim();
    if pattern == "*" {
        return format!("Everything else · {provider_label}");
    }
    let stem = pattern.trim_matches('*');
    let family = title_case(stem.trim_matches(|c| c == '-' || c == '.'));
    if pattern.contains('*') {
        format!("{family} models · {provider_label}")
    } else {
        format!("{family} · {provider_label}")
    }
}

fn title_case(id: &str) -> String {
    id.split(['-', '_', '.'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}
