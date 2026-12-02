<div align="center">
  <a href="https://systemprompt.io">
    <img src="https://systemprompt.io/logo.svg" alt="systemprompt.io" width="150" />
  </a>
  <p><strong>Production infrastructure for AI agents</strong></p>
  <p><a href="https://systemprompt.io">systemprompt.io</a> • <a href="https://systemprompt.io/documentation">Documentation</a> • <a href="https://github.com/systempromptio/systemprompt-core">Core</a> • <a href="https://github.com/systempromptio/systemprompt-template">Template</a></p>
</div>

---

# Web extension

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../demo/recording/svg/output/dark/11-web-config.svg">
    <source media="(prefers-color-scheme: light)" srcset="../../demo/recording/svg/output/light/11-web-config.svg">
    <img alt="web extension terminal demo" src="../../demo/recording/svg/output/dark/11-web-config.svg" width="100%">
  </picture>
</div>

`systemprompt-web-extension` is the Enterprise Demo's web member: the admin
console, the public site and the publish pipeline, compiled into the binary
and registered with the core runtime as one `WebExtension`. Content storage,
search and the content HTTP API are core's (`systemprompt::content`); this
extension adds only what the template needs on top.

## Crates

| Crate | Path | What it holds |
|-------|------|---------------|
| `systemprompt-web-extension` | `src/` | The facade: `WebExtension`, its routes, assets, page data providers, jobs and schema list |
| `systemprompt-web-admin` | `admin/` | The `/admin` console (server-rendered from `storage/files/admin/templates/`), its JSON API under `/api/public/admin`, governance webhooks, exports and the console's jobs |
| `systemprompt-web-content` | `content/` | Template-specific enrichment over core's content domain |
| `systemprompt-web-jobs` | `jobs/` | `publish_pipeline` and its content sub-jobs (ingestion, prerender, `llms.txt`, `robots.txt`) |
| `systemprompt-web-shared` | `shared/` | Config schemas and loaders, branding, id newtypes, the console asset jobs |
| `systemprompt-web-site` | `site/` | Public homepage, docs and navigation providers, and the embedded site partials |

## Features

Each flavour selects capabilities; each feature turns on the matching console
page group and the contributions that need it.

| Feature | Adds |
|---------|------|
| `gateway` | AI gateway pages: requests, cost, quotas, routes |
| `mcp` | `gateway` plus MCP servers, the marketplace and tool governance |
| `agents` | `mcp` plus agents, conversations and the analysis pages |
| `content` | The public site, the content jobs and the content enrichment |

## Configuration

Web settings live in `services/web/config.yaml` and content sources in
`services/content/config.yaml`, both reached through the `includes:` list
of `services/config/config.yaml`. Unknown keys fail at load time.

## Exports

Every console table exports through `GET /admin/export/{dataset}` (CSV,
JSON, JSON Lines or Markdown, with `columns=` and the page's own filters) and counts
through `GET /admin/export/{dataset}/preview`. Conversation transcripts are
`/admin/export/transcripts[/{context_id}]`.

## Schema

`schema/` holds the extension's migrations, applied by core at boot in file
order. Migrations are history: never edit or renumber an applied one (see the
repository `CLAUDE.md` for retirements and `@supersedes-checksum`).

## Assets

CSS lives in `storage/files/css/` and is registered in
`src/extension.rs` `required_assets()`; `just publish` bundles it and
copies every asset to `web/dist/`.
