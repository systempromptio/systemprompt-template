# Moving the knowledge base out of core, onto Drive and Brain, into a template extension

Most of what the knowledge base needs is already in core's Drive and Brain. One seam is truly needed in core: a way to stop a folder inheriting its parent's grants. Two more are optional. Everything else moves to the template as one extension with three crates.

All findings come from reading committed `HEAD` in both checkouts. I wrote nothing and ran no builds.

Two of the brief's assumptions don't hold:
- **Core's mobile client has no knowledge calls.** Nothing under `crates/app/mobile` at core `HEAD` mentions knowledge. The phone reaches knowledge only through the template's UI workspace (`extensions/ui/Cargo.toml:183`, `systemprompt-knowledge-entry` with feature `client`), and `extensions/mobile/core` doesn't link it.
- **Template extensions are not registered through `inventory`.** The template's `CLAUDE.md` says they are, but the code composes them by hand: `src/lib.rs:24-26` runs `systemprompt::reference().with(web::WebExtension)` and `.with(mcp::SystempromptMcpExtension)`.

## 1. What the two core crates hold, and who else refers to knowledge

**`crates/domain/knowledge` (`systemprompt-knowledge`): 6,512 lines of Rust, about 90 cached `.sqlx` queries.**
- **Modules:** `access` (`caller`, the closure and inheritance rule), `answer` (`confidence`, `context`, `prompt`, `rerank`, `service`, `synopsis`), `assets` (`limits`, `markdown`, `sniff`, `store`), `ingest` (`bisect`, `chunker`, `embed`, `hash`, `indexer`, `job`, `reindex`, `store`, `synopses`, `text`), `language`, `model`, `properties`, `repository` (19 files, including `closure.rs`, `grants.rs`, `tree.rs`, `variants.rs`, `vectors.rs`, `search_store.rs` and `queue.rs`), `search` (`dedup`, `filter`, `fusion`, `scope`, `snippet`, `service`, `store`).
- **Tables (16)**, all in `src/schema/*.sql` and listed in `KNOWLEDGE_SCHEMAS`:
  - The store: `knowledge_spaces`, `knowledge_documents`, `knowledge_variants`, `knowledge_revisions`, `knowledge_grants`, `knowledge_access` (the access closure).
  - The index: `knowledge_chunks`, `knowledge_vectors` (pgvector, guarded by `knowledge_enable_vectors()` in `KNOWLEDGE_ROUTINES`), `knowledge_index_jobs`.
  - Files: `knowledge_assets`, `knowledge_uploads`.
  - Admin and logs: `knowledge_admin_audit`, `knowledge_embedding_usage`, `knowledge_query_cache`, `knowledge_rag_rules`, `knowledge_search_log`.
- **Member:** `KnowledgeExtension` (id `knowledge`) contributes the schemas, the routine, `cross_table("users")` and the job `KnowledgeIndexJob` (`knowledge_index`). It has no numbered migrations.

**`crates/entry/knowledge` (`systemprompt-knowledge-entry`): 6,136 lines.**
- **Features:** `backend`, `http`, `adapter`, `mcp`, `server`, `client`.
- **Modules:**
  - `ai/` (`classify`, `embedder`, `model`, `writer`).
  - `backend/` holds the `KnowledgeBackend` trait, `KnowledgeFailure`, `KnowledgeRequestCaller`, `KnowledgeStoreBackend` and `adapter/{access,documents,files,levels,retrieval,tree}`.
  - `http/` (`access`, `admin`, `assets`, `read`, `write`, `signed`, `mount`).
  - `mcp/` (`catalog`, `catalog_io`, `files`, `links`, `read`, `write`, `toolset`).
  - `client/` (`KnowledgeApi`, `KnowledgeClient` over HTTP in `routes.rs`, and a fake).
  - `job/keys.rs`, `paths.rs`.
- **Routes** (`paths.rs`): `/api/v1/knowledge` with `/tree`, `/spaces[/{id}[/access]]`, `/documents/{id}` plus `/variants[/{lang}[/revisions]]`, `/move`, `/trash`, `/restore`, `/access`, `/inherit`, `/assets`, then `/assets/{id}[/stream|/signed]`, `/people`, `/search`, `/answer`. The admin routes `/api/v1/admin/knowledge/{console,reindex}` are owned by `KnowledgeHttpExtension` (`knowledge-http`), which declares `requires::<DynKnowledgeBackend>()`.
- **MCP tools:** `knowledge_tree`, `knowledge_spaces`, `knowledge_read`, `knowledge_search`, `knowledge_answer`, `knowledge_create`, `knowledge_create_tree`, `knowledge_update`, `knowledge_move`, `knowledge_trash`, `knowledge_metadata`, `knowledge_metadata_schema`, `knowledge_export`, `knowledge_asset_upload`, `knowledge_asset_link`, `knowledge_request_upload`.

**Core references outside the two crates (filtered of "acknowledge" and the unrelated `knowledge-bank` MCP fixtures):**

| Area | Path and symbol |
|---|---|
| Workspace | `Cargo.toml:44,79,428,461` |
| Facade | `systemprompt/Cargo.toml:67,217-220,262,345-346` (the `knowledge` feature, and `knowledge` inside a bundle list at line 262) |
| Composition | `systemprompt/src/composition/reference.rs:35-36` (the id list), `:136-137` (`KnowledgeExtension`), `:199-201` (`KnowledgeHttpExtension`) |
| Reserved routes | `crates/shared/extension/src/reserved/mod.rs:163,221,242,269` (`CoreId::KnowledgeHttp`), `reserved/shapes/mod.rs:57,279-283` (`KNOWLEDGE_LIMITS`), `router/shape/mod.rs:79` (`ApiBase::AdminKnowledge`) |
| Paths | `crates/shared/models/src/modules/api_paths/mod.rs:177` (`ADMIN_KNOWLEDGE`) |
| Wire models | `crates/shared/models/src/knowledge/{access,document,exchange,input,language,mod,space,variant}.rs` and `lib.rs:98` |
| Identifiers | `crates/shared/identifiers/src/knowledge.rs` (six `Knowledge*Id` types), `lib.rs:88,164-166` |
| Tests | `crates/tests/Cargo.toml:74,115,352,393`; `crates/tests/common/migrate/{Cargo.toml:34,src/lib.rs:37}`; `crates/tests/unit/domain/knowledge/**` and `unit/entry/knowledge/**` (131 tests); `crates/tests/unit/systemprompt/src/core_ids.rs:26,47` (`KnowledgeHttp => 16`) |
| Scripts | `scripts/units.txt:68-69`, `scripts/test-shard.sh:20` |
| Docs | `documentation/future/README.md:427,430` |

**Template references today:**
- `extensions/ui/Cargo.toml:183` and `hosts/desktop/Cargo.toml:40` (`systemprompt-knowledge-entry`).
- `ui-views/src/knowledge/**`, `hosts/desktop/src/live/knowledge/**`, `ui-phone/src/{live,state,view,bind}/knowledge*`, and their tests (`ui-views/tests/knowledge_*.rs`, `ui-phone/tests/knowledge_tests.rs`). Nineteen files import `systemprompt_models::knowledge` or the `Knowledge*Id` types.
- Docs `docs/ui/dynwork-parity.tsv` and similar.

## 2. Each knowledge concept against Drive and Brain

Drive's server side lives in `crates/domain/files` (the documents module), `crates/app/documents` and `crates/entry/files`. `crates/domain/drive` is only the device-side sync client.

| Concept | Decision | Concrete core pieces |
|---|---|---|
| Space | Extension table on top of a Drive root folder | `document_folders` with `parent_id IS NULL`, created by `DocumentService::create_folder` (`service/folders.rs:31`). The extension adds `kb_spaces(folder_id PK, slug, langs, property_schema)`. |
| Document tree | Reuse Drive as is | A knowledge node is a Drive folder; children are subfolders. `move_folder` (`folder_moves.rs:83`), `ancestor_ids`, and trash through `deleted_at`. Sibling order goes in extension table `kb_nodes(folder_id, position)`. |
| Language variant and revisions | Reuse Drive, plus extension metadata | One `format='markdown'` Drive document per language in the node folder, named `<lang>.md`. Revisions and the expected-revision check come from Drive's commit path (`head_revision_id`, `document_revisions`, `move_head`). The title and description go in extension table `kb_variants(document_id, folder_id, lang, title, description, properties jsonb)`. |
| Typed properties | Keep in the extension | The `knowledge::properties` code and the space schema move. Drive has no metadata column. |
| Grants and subjects (user, role, group) | Reuse Drive as is | `document_grants` on a folder, and `DocumentAccessService::level_of` already walks the folder ancestor chain. `subject_pairs` (`access/subjects.rs`) adds every `SubjectAttributeProvider` dimension, and the template's `extensions/web/admin/src/authz/group.rs` `GroupAttributeProvider` already feeds groups from `extensions/web/schema/23_groups_projects.sql`. So group grants need no core change and no extension table. Map `KnowledgeLevel` (`crates/shared/models/src/knowledge/access.rs:27`) onto Drive's `view/comment/edit/share/own`. |
| Breaking inheritance (`inherit_access = false`) | **Seam S1 in core** | Drive's resolver has no stop. Add `document_folders.inherit_grants BOOLEAN NOT NULL DEFAULT true` (files migration `048_folder_inherit_grants.sql`). Have `level_of` / `effective_level` cut the chain at a folder where it is false, and expose `DocumentService::set_folder_inherit`. This is a general Drive feature, not knowledge logic. |
| Access panel (own / inherited / effective) | Reuse with a check | `service/access_view.rs` and `service/grants.rs`. If they don't return inherited rows per folder, that is a small read added to S1. |
| Ingest trigger | Reuse, no seam (with an optional seam S2) | First version: an extension job reconciles `documents.head_revision_id` against `kb_index_state`. Optional S2: a `landing_observer` method on `DocumentsSlotBuilder` (`crates/domain/files/src/contract.rs`), called after a head moves. Drive already emits `document.revision.landed` through `brain_notice.rs`. |
| Text extraction for indexing | Reuse as is | Read `CoreSeam<dyn SourceContent, DocumentSourceContent>` (`crates/shared/traits/src/core_seam.rs`), which the brain already uses to read Drive documents without a user, from `Resolved` in the extension's factory. Fall back to `DocumentService::plain_text` as the asking user. |
| Chunks, FTS per language, vectors, hybrid fusion, rerank | Keep in the extension | `kb_chunks`, `kb_vectors` (keep the guarded `enable_vectors` routine), `kb_index_jobs`. Drive's `document_text_index` is whole-document with one text-search config, so it is not enough. Core has no pgvector anywhere else. Embeddings come from `AiService::embed` (`crates/domain/ai/.../service/embedding.rs:30`). |
| Filtering hits by access | Reuse as is (seam S3 only if too slow) | `CoreSeam<dyn SourceAccess, DocumentSourceAccess>`, the brain's "may this user see this source" check. If a per-hit check is too slow, S3 makes listing.rs `hook_visible` (now `pub(super)`) a public batch `DocumentService::visible_ids(who, &[DocumentId])`. |
| Answers | Extension code on core AI | `answer/*` moves, calling `AiService` as the asking person. Brain recall can be mixed in through `BrainHandle`; that's optional. |
| Brain integration | Reuse the existing seams | Knowledge documents are Drive documents, so the brain already captures facts from them. To surface knowledge chunks in model recall, contribute a `FactRetriever` with `c.slot::<BrainSlot>()` (`crates/domain/brain/src/contract.rs`). No new seam. |
| Assets | Reuse Drive as is | `format='file'` documents in the node folder through `create_from_file` and the upload routes. A `_files` subfolder or a `kb_assets(document_id, folder_id)` tag tells them apart from variants. |
| Signed links | Reuse Drive (owner to confirm) | `document_public_links` and `create_public_link` (`service/external.rs:123`), served by `crates/entry/files/src/http/mod.rs:132`. The alternative is keeping the extension's own HMAC route. |
| People picker | Reuse | The users directory through the facade. |
| Admin (console, reindex, audit, usage, search log, cache, RAG rules) | Keep in the extension | Extension tables and routes. |

**Seams in core: S1 is needed; S2 and S3 are optional.** Everything else uses Drive, Brain, AI and authz as they stand.

## 3. Where it lands in the template

**How existing extensions are built and registered:**
- `extensions/web` is one member, `WebExtension`. Its `src/extension_impl.rs::contribute` adds the schemas from `src/schemas.rs` (`include_str!` of `schema/NN_*.sql` into `SchemaDefinition::sql_only`), then `c.migrations(migrations())` (discovered by `build.rs` with `extension_migrations`, now at `100_…`), seeds, `c.routes(route_set())`, jobs, and `contribute_subject_attributes`.
- Its sibling crates (`shared`, `admin`, `content`, `site`, `jobs`) are plain libraries.
- MCP tools follow `extensions/mcp/systemprompt/src/extension.rs`: `c.slot::<ToolsetSlot>().toolset(TOOLSET_ID, build)`.
- Composition is `src/lib.rs`, using `.with(...)`.
- The sqlx offline cache is the root `.sqlx/`; web has no cache of its own.
- Workspaces are listed in `scripts/workspaces.txt`: the root `Cargo.toml` members, `tests/Cargo.toml` (`unit/web`, `unit/mcp`, `integration/*`), and the excluded `extensions/ui` and `extensions/mobile/core`.

**Proposed layout:**

| Crate | Path | Workspace | Holds |
|---|---|---|---|
| `systemprompt-knowledge-wire` | `extensions/knowledge/wire` | root, and a path dependency from `extensions/ui` and `extensions/mobile/core` | The wire types and identifiers moved from core, `paths.rs`, the client trait (`KnowledgeApi`), the HTTP client and the fake. It depends only on core crates the UI already pins (`systemprompt-identifiers`, `-models`), so all three lockfiles resolve the same rev. |
| `systemprompt-knowledge-extension` | `extensions/knowledge` | root | `KnowledgeExtension` (id `knowledge`): `schema/NN_kb_*.sql`, `schema/migrations/001_…` with its own sequence, `build.rs`, repository, ingest, search, answer, `http/`, jobs, and the Brain `FactRetriever`. |
| MCP toolset (feature `mcp`) | `extensions/knowledge/src/mcp` | root | `c.slot::<ToolsetSlot>().toolset("knowledge", …)` |

- **Composition:** `src/lib.rs` adds `.with(knowledge::KnowledgeExtension)`.
- **Tests:** a new `tests/unit/knowledge` (the current core unit tests, ported) and `tests/integration/knowledge` (Postgres; the vector arm stays optional).
- **UI:** `extensions/ui` swaps `systemprompt-knowledge-entry` for a path dependency on `wire`. Import paths change in `ui-views/src/knowledge`, `hosts/desktop/src/live/knowledge/service.rs` and `ui-phone`.
- **Mobile:** `extensions/mobile/core` gains a `knowledge` feature that adds `wire` and the fork's own exported calls in `src/phone/services.rs`.
- **Groups:** yes, use the web extension's groups. The grant subject kind should be the group dimension's `rule_type` string. Read it in `extensions/web/admin/src/authz/group.rs`; I did not confirm it is `"group"`. The knowledge extension then depends on nothing in web except that this provider is composed.

## 4. Deletions, replacements, and commit order

**Commit order** (core is pushed first each time, then pinned):
1. **Core C1 (seams):** add S1, plus S2 and S3 if chosen. Take `knowledge` out of the facade bundle at `systemprompt/Cargo.toml:262`, so the template's `features=["core"]` no longer composes the core member and its routes. The crates stay in the workspace and keep compiling.
2. **Template T1:** run `just core-pin <C1>`. Land the extension, wire, UI, mobile and tests in one commit. It owns `/api/v1/knowledge` and its admin routes, using whatever prefix the reserved-route rules let a non-core member take.
3. **Core C2 (deletion):** remove both crates, `shared/models/src/knowledge` and `lib.rs:98`, `identifiers/src/knowledge.rs` and its re-exports, `CoreId::KnowledgeHttp` with its shape, limits and `ApiBase::AdminKnowledge`, `ApiPaths::ADMIN_KNOWLEDGE`, the composition lines, the facade feature and dependencies, the workspace and test-workspace entries, the `migrate` member, `units.txt`, `test-shard.sh`, and the test crates. Renumber `core_ids.rs`. Add a README section 11 entry recording the move. Nothing replaces these references in core; their content now lives in the template's `wire` and extension crates.
4. **Template T2:** `just core-pin <C2>`. Nothing in the template still names the core crates after T1, so this only moves the pin.

**Lanes with disjoint paths:**
- **A. Core seams and C2:**
  - C1: `crates/domain/files/src/documents/{access,service}/**`, `crates/domain/files/schema/{document_folders.sql,migrations/048_*}`, `crates/domain/files/src/contract.rs`, `systemprompt/Cargo.toml`.
  - C2, later: every core path listed in section 1.
- **B. Wire and client:** `extensions/knowledge/wire/**`.
- **C. Extension server:** `extensions/knowledge/{Cargo.toml,build.rs,schema/**,src/**}` except `src/mcp`, plus root `Cargo.toml`, `src/lib.rs` and `.sqlx/`.
- **D. MCP toolset:** `extensions/knowledge/src/mcp/**`.
- **E. UI and mobile:** `extensions/ui/**` knowledge paths and `extensions/mobile/core/**`.
- **F. Tests:** `tests/Cargo.toml`, `tests/{unit,integration}/knowledge/**`.

B goes first, or its trait and types are fixed up front, because C, D and E depend on it. A's C1 blocks C's use of S1.

## 5. Risks, and decisions only the owner can make

**Risks:**
- **Reserved paths.** `/api/v1/knowledge` may be refused to a non-core member by the reserved-route table (`reserved/mod.rs`). If so, the extension needs another prefix, or a slot for extension-owned API paths.
- **sqlx cache.** The root `.sqlx/` has to be regenerated with `just prepare` against a database where the `kb_*` tables exist.
- **pgvector.** It stays optional, behind the extension's guarded routine.
- **Folder per node.** Modelling a node as a folder plus one document per language changes how Drive's own browser shows the knowledge base. It may need a filter (for example a space marker on the root folder) so knowledge spaces don't clutter "Mine".
- **Unrelated failures.** `extensions/web/admin` does not compile upstream (uncached sqlx queries), so the root build and clippy were red before this work started.

**Decisions for the owner:**
1. **Which feature is called "Brain"?** Phase 5 left this open. My proposal: core's Brain keeps the name, and this extension is "Knowledge".
2. **Folder-per-node:** accept modelling a node as a Drive folder with one Drive document per language, or ask core for a "document with children" primitive.
3. **Breaking inheritance:** confirm S1 as a core Drive feature, or drop DynWork's inherit toggle.
4. **Ingest trigger:** a reconcile job only, or also the S2 landing observer.
5. **Signed links:** Drive public links in place of the per-asset HMAC links (expiry and password behaviour differ).
6. **Old tables:** whether anything in deployed or dev databases holds `knowledge_*` rows. If not, C2 drops the tables; if so, the extension needs a one-time import from them before core retires them.
7. **The ruling's "remote execution":** "build the proper seam and extension" was said about plans, not this. Confirm it doesn't also apply to the knowledge answer path, for example running the answer on a device.

### Critical Files for Implementation
- /var/www/html/core-future/crates/domain/files/src/documents/access/subjects.rs
- /var/www/html/core-future/crates/domain/files/src/contract.rs
- /var/www/html/core-future/systemprompt/src/composition/reference.rs
- /var/www/html/core-future/crates/entry/knowledge/src/backend/mod.rs
- /var/www/html/template-future/extensions/web/src/extension_impl.rs
