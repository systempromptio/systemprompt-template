//! Loads the configured marketplace catalog.

use systemprompt::manifest::ServicesConfig;
use systemprompt::manifest::services::MarketplaceConfig;

pub(crate) fn load_marketplaces(services: &ServicesConfig) -> Vec<MarketplaceConfig> {
    let mut entries: Vec<MarketplaceConfig> = services.marketplaces.values().cloned().collect();
    entries.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
    entries
}
