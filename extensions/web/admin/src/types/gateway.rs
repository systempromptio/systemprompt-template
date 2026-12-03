//! Gateway route and settings value types.

use serde::{Deserialize, Serialize};
use systemprompt::manifest::services::GatewayRoute;

/// A `gateway.routes:` entry exactly as core's `services/ai/gateway.yaml`
/// declares it: the editor reads and writes core's own route type.
pub type GatewayRouteView = GatewayRoute;

#[derive(Debug, Clone, Serialize, Default)]
pub struct GatewayConfigView {
    pub enabled: bool,
    pub auth_scheme: String,
    pub inference_path_prefix: String,
    pub routes: Vec<GatewayRouteView>,
    pub source_path: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateGatewaySettingsRequest {
    pub enabled: Option<bool>,
    pub auth_scheme: Option<String>,
    pub inference_path_prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReorderRoutesRequest {
    pub order: Vec<usize>,
}
