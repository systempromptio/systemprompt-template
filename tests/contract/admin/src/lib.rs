//! HTTP contract coverage for the admin plane.
//!
//! Every route in `extensions/web/admin/src/routes/{admin,ssr}.rs`
//! is driven end-to-end through the *real* router — assembled exactly as
//! `extensions/web/src/router` assembles it — under three
//! principals: anonymous, authenticated non-admin, and admin.
//!
//! The suite asserts two properties that matter more than any individual
//! status code:
//!
//! - **No route 500s on a well-formed request.** A handler that swallows a
//!   database failure into a rendered page, or that panics on an unknown id,
//!   fails here.
//! - **The table is exhaustive.** `route_source` re-reads the route modules and
//!   asserts every path they mount has a contract entry, so a new route cannot
//!   land uncovered.
//!
//! On top of those it pins the observed status of every (route, principal)
//! pair against a checked-in baseline, so a refactor that shifts a status
//! shows up as a reviewable diff rather than a silent behaviour change.
//!
//! Everything runs against a throwaway database created on the server named by
//! `SYSTEMPROMPT_TEST_DATABASE_URL`; the suite self-skips when no server is
//! configured, and `just test-contract` refuses to skip.

#[cfg(test)]
mod access_control_contract;
#[cfg(test)]
mod analysis_lifecycle_distribution_contract;
#[cfg(test)]
mod analysis_report_generation_contract;
#[cfg(test)]
mod analysis_reports_contract;
#[cfg(test)]
mod app;
#[cfg(test)]
mod approvals_contract;
#[cfg(test)]
mod baseline;
#[cfg(test)]
mod bridge_device_link_contract;
#[cfg(test)]
mod bridge_device_link_ui_contract;
#[cfg(test)]
mod bridge_whoami_contract;
#[cfg(test)]
mod catalog_contract;
#[cfg(test)]
mod connector_accounts_contract;
#[cfg(test)]
mod dashboard_query_scaling;
#[cfg(test)]
mod devices_contract;
#[cfg(test)]
mod error_contract;
#[cfg(test)]
mod gateway_catalog_contract;
#[cfg(test)]
mod gateway_page_contract;
#[cfg(test)]
mod globals;
#[cfg(test)]
mod groups_contract;
#[cfg(test)]
mod handler_errors;
#[cfg(test)]
mod handler_variants;
#[cfg(test)]
mod hooks_track_contract;
#[cfg(test)]
mod judge_all_scope_contract;
#[cfg(test)]
mod login_contract;
#[cfg(test)]
mod marketplace_versions_contract;
#[cfg(test)]
mod pat_export_contract;
#[cfg(test)]
mod principal;
#[cfg(test)]
mod registration_security_contract;
#[cfg(test)]
mod rejected_request_contract;
#[cfg(test)]
mod req_025_time_bound;
#[cfg(test)]
mod roles_contract;
#[cfg(test)]
mod roles_entitlements_contract;
#[cfg(test)]
mod route_source;
#[cfg(test)]
mod secrets_contract;
#[cfg(test)]
mod self_service_contract;
#[cfg(test)]
mod share_contract;
#[cfg(test)]
mod ssr_access_control_audience_contract;
#[cfg(test)]
mod ssr_access_control_entities_contract;
#[cfg(test)]
mod ssr_analysis_coverage;
#[cfg(test)]
mod ssr_analytics_contract;
#[cfg(test)]
mod ssr_deep_contract;
#[cfg(test)]
mod ssr_tools_artifacts_coverage;
#[cfg(test)]
mod status_contract;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod user_management_contract;
#[cfg(test)]
mod webhook_contract;
#[cfg(test)]
mod write_boundaries;
