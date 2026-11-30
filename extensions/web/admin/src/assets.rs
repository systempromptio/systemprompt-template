//! Static asset manifest for the admin dashboard.
//!
//! The admin crate owns the front-end it serves: per-page scripts under
//! `storage/files/js/pages/`, the service modules and components those pages
//! import, the fonts stylesheet and the generated `admin-bundle.css`. The
//! facade merges this with the public-site manifest in `required_assets`.

use std::path::Path;

use systemprompt::extension::{AssetDefinition, AssetPaths, AssetType};

macro_rules! svc_js {
    ($p:expr, $name:literal) => {
        AssetDefinition::js($p.join($name), concat!("js/services/", $name))
    };
}

macro_rules! page_js {
    ($p:expr, $name:literal) => {
        AssetDefinition::js($p.join($name), concat!("js/pages/", $name))
    };
}

#[must_use]
pub fn admin_assets(paths: &dyn AssetPaths) -> Vec<AssetDefinition> {
    let storage_css = paths.storage_files().join("css");
    let storage_js = paths.storage_files().join("js");

    let mut assets = page_js_assets(&storage_js);
    assets.extend(shared_js_assets(&storage_js));
    assets.push(admin_bundle_css(&storage_css));
    assets.push(AssetDefinition::css(
        storage_css.join("core/fonts.css"),
        "css/core/fonts.css",
    ));
    assets.push(AssetDefinition::css(
        storage_css.join("requirements-review.css"),
        "css/requirements-review.css",
    ));
    assets.extend([
        page_js!(&storage_js.join("pages"), "admin-report-print.js"),
        page_js!(&storage_js.join("pages"), "management-department-detail.js"),
        page_js!(&storage_js.join("pages"), "management-departments.js"),
        page_js!(&storage_js.join("pages"), "profile-odoo.js"),
        AssetDefinition::js(
            storage_js.join("services/admin-token.js"),
            "js/services/admin-token.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/webauthn-passkey-helpers.js"),
            "js/services/webauthn-passkey-helpers.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/webauthn-passkey.js"),
            "js/services/webauthn-passkey.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/webauthn-utils.js"),
            "js/services/webauthn-utils.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/odoo-login.js"),
            "js/services/odoo-login.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/webauthn-login.js"),
            "js/services/webauthn-login.js",
        ),
        AssetDefinition::js(
            storage_js.join("services/webauthn-register.js"),
            "js/services/webauthn-register.js",
        ),
    ]);
    assets.push(AssetDefinition::js(
        storage_js.join("admin-report-bridge.js"),
        "js/admin-report-bridge.js",
    ));
    assets.push(AssetDefinition::js(
        storage_js.join("admin-report-shell.js"),
        "js/admin-report-shell.js",
    ));
    assets
}

fn page_js_assets(storage_js: &Path) -> Vec<AssetDefinition> {
    let pages = storage_js.join("pages");
    vec![
        page_js!(&pages, "admin-access-control.js"),
        page_js!(&pages, "admin-verify-pending.js"),
        page_js!(&pages, "admin-register.js"),
        page_js!(&pages, "admin-register-ui.js"),
        page_js!(&pages, "admin-models.js"),
        page_js!(&pages, "admin-demo-trace.js"),
        page_js!(&pages, "admin-demo-register.js"),
        page_js!(&pages, "admin-access-tokens.js"),
        page_js!(&pages, "admin-approvals.js"),
        page_js!(&pages, "admin-bridge-setup.js"),
        page_js!(&pages, "admin-contexts.js"),
        page_js!(&pages, "admin-devices.js"),
        page_js!(&pages, "admin-entities.js"),
        page_js!(&pages, "admin-entity-access.js"),
        page_js!(&pages, "admin-gateway.js"),
        page_js!(&pages, "admin-gateway-policies.js"),
        page_js!(&pages, "admin-governance.js"),
        page_js!(&pages, "admin-group-access.js"),
        page_js!(&pages, "admin-group-assign.js"),
        page_js!(&pages, "admin-group-detail.js"),
        page_js!(&pages, "admin-groups.js"),
        page_js!(&pages, "admin-project-detail.js"),
        page_js!(&pages, "admin-project-report.js"),
        page_js!(&pages, "admin-projects.js"),
        page_js!(&pages, "admin-requests.js"),
        page_js!(&pages, "admin-roles.js"),
        page_js!(&pages, "admin-settings.js"),
        page_js!(&pages, "admin-setup-verified.js"),
        page_js!(&pages, "admin-sync.js"),
        page_js!(&pages, "admin-user-access.js"),
        page_js!(&pages, "admin-user-detail.js"),
        page_js!(&pages, "admin-users.js"),
        page_js!(&pages, "connect-code.js"),
        page_js!(&pages, "connectors.js"),
        page_js!(&pages, "admin-login.js"),
    ]
}

fn shared_js_assets(storage_js: &Path) -> Vec<AssetDefinition> {
    let p = storage_js.join("services");
    let mut v = service_core_js(&p);
    v.extend(service_utils_js(storage_js));
    v.extend(keyboard_components_js(storage_js));
    v.extend([
        svc_js!(&p, "webauthn-helpers.js"),
        svc_js!(&p, "webauthn-login-ui.js"),
        svc_js!(&p, "webauthn-session.js"),
        AssetDefinition::js(
            storage_js.join("utils/storage-safe.js"),
            "js/utils/storage-safe.js",
        ),
        AssetDefinition::js(storage_js.join("utils/fuzzy.js"), "js/utils/fuzzy.js"),
    ]);
    v
}

fn service_core_js(p: &Path) -> Vec<AssetDefinition> {
    vec![
        svc_js!(p, "api.js"),
        svc_js!(p, "auth.js"),
        svc_js!(p, "bootstrap.js"),
        svc_js!(p, "command-sources.js"),
        svc_js!(p, "commands.js"),
        svc_js!(p, "confirm.js"),
        svc_js!(p, "connector-labels.js"),
        svc_js!(p, "dropdown.js"),
        svc_js!(p, "events.js"),
        svc_js!(p, "export-columns.js"),
        svc_js!(p, "export-formats.js"),
        svc_js!(p, "export-preview.js"),
        svc_js!(p, "export-scope.js"),
        svc_js!(p, "export-url.js"),
        svc_js!(p, "export.js"),
        svc_js!(p, "filter-ribbon.js"),
        svc_js!(p, "header-actions.js"),
        svc_js!(p, "header-search-list.js"),
        svc_js!(p, "header-search.js"),
        svc_js!(p, "nav-groups.js"),
        svc_js!(p, "optimistic.js"),
        svc_js!(p, "scope.js"),
        svc_js!(p, "shortcut-registry.js"),
        svc_js!(p, "shortcuts.js"),
        svc_js!(p, "sidebar.js"),
        svc_js!(p, "table-expand.js"),
        svc_js!(p, "toast.js"),
        svc_js!(p, "validity.js"),
        svc_js!(p, "view-transitions.js"),
    ]
}

fn service_utils_js(storage_js: &Path) -> Vec<AssetDefinition> {
    vec![
        AssetDefinition::js(
            storage_js.join("components/sp-toast.js"),
            "js/components/sp-toast.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-confirm-dialog.js"),
            "js/components/sp-confirm-dialog.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-confirm-dialog-view.js"),
            "js/components/sp-confirm-dialog-view.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-copy.js"),
            "js/components/sp-copy.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-tabs.js"),
            "js/components/sp-tabs.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-help.js"),
            "js/components/sp-help.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-table-select.js"),
            "js/components/sp-table-select.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-chart.js"),
            "js/components/sp-chart.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-evidence-lightbox.js"),
            "js/components/sp-evidence-lightbox.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-chart-scale.js"),
            "js/components/sp-chart-scale.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-chart-draw.js"),
            "js/components/sp-chart-draw.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-chart-tooltip.js"),
            "js/components/sp-chart-tooltip.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-sync-plane.js"),
            "js/components/sp-sync-plane.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-access-review.js"),
            "js/components/sp-access-review.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-transcript.js"),
            "js/components/sp-transcript.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-report-poll.js"),
            "js/components/sp-report-poll.js",
        ),
    ]
}

// Why: the command palette and the shortcut sheet are one keyboard surface,
// registered apart from the general components so each list stays readable.
fn keyboard_components_js(storage_js: &Path) -> Vec<AssetDefinition> {
    vec![
        AssetDefinition::js(
            storage_js.join("components/sp-command-palette.js"),
            "js/components/sp-command-palette.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-command-palette-view.js"),
            "js/components/sp-command-palette-view.js",
        ),
        AssetDefinition::js(
            storage_js.join("components/sp-shortcut-sheet.js"),
            "js/components/sp-shortcut-sheet.js",
        ),
    ]
}

// Why: the bundle is generated by `bundle_admin_css`, so it is optional at
// registration time; a fresh checkout has not produced it yet.
fn admin_bundle_css(storage_css: &Path) -> AssetDefinition {
    AssetDefinition::builder(
        storage_css.join("admin-bundle.css"),
        "css/admin-bundle.css",
        AssetType::Css,
    )
    .optional()
    .build()
}
