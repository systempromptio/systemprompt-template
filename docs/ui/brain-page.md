# The Brain page

The Brain is core's team memory of facts. The desktop shows it as one page on the kit's page scaffold (`components::page::Page`): a header with the title, the line "What your team's agents know, where it came from and whether it is used" and **Add a fact**, then five tabs. Each tab opens with one sentence saying what it is for. Views live in `extensions/ui/crates/ui-views/src/brain/`; the host wiring in `extensions/ui/hosts/desktop/src/live/destinations/brain*.rs`. Core is pinned at `pin/brain-reads` (`ea1f720b8`), whose `BrainService` carries every read and write below.

Brain stays a destination, not a `crates/ui-sections` section: `check-section-closure.sh` only keeps `ui-sections` free of host crates and drawing, no gate or plan requires a destination to move, and the Brain has one host (the desktop over the harness's `BrainService`; the phone has no Brain binding yet).

| Tab | What it is for | Data source | Actions |
|-----|----------------|-------------|---------|
| Overview | How much the team's agents know and whether they use it. Figure cards: live facts, recalled in the last 30 days (facts given to sessions), awaiting review, disputed. A table of kinds by name: live facts, times recalled, cited rate, corrected rate, review due, use. A kind with live facts and no recall is flagged "Never recalled" in a warning callout that says what that means and what to do. | `BrainService::overview` (`BrainOverview`). | Open a kind (its chip, or Open its facts on a flag). |
| Facts | Find a fact, see where it came from and act on it. Toolbar: search, kind chips from `kinds()`, status chips, topic chips from `topics()`, list or cards. Facts are grouped by kind under the kind's name. | Words in the search box go to `BrainService::search` on Enter; `kind:id` filters by subject through `facts()`; an empty box lists through `facts()`, paged with Load more. Topic narrows the loaded facts. | Open a fact; Confirm, Pin or Unpin, Remove (asked twice) on a card. |
| Graph | The subjects your facts are about and the links facts draw between them. One node per subject, sized by its facts, grouped and coloured by the kind most of them are (a legend names the kinds), the most linked subject of each kind its hub (folded behind a count when the kind holds more than twelve), edges named by the field or kind that links them. A toolbar: find a subject, neighbours or two steps, by kind or radial, fit, kind and topic chips, and a count line ("N subjects, M links; showing the most connected" when core truncated). | `BrainService::graph`; focusing a node in a truncated graph, or finding a `kind:id` not loaded, re-reads `graph(subject, depth)`. The Facts search words also mark matching nodes. | Selecting a node opens its facts beside the canvas (`BrainService::subject`), each opening the fact; an empty graph says that links come from facts whose fields name another subject. |
| Activity | What the Brain gave each agent session, and what it held back. Recalls by day (Today, Yesterday, then the date) with the client, the session and the counts; Load earlier recalls pages on. Admins switch between Mine and Everyone. | `BrainService::recalls` (`mine` is always true for a non-admin), `recall(id)` for the one opened. | Open a recall: the facts given with what became of each (cited, corrected, given but not used), how many were held back for each reason in words; That was wrong disputes the fact; a fact row opens it. |
| Review | What needs a decision: disputed facts, facts due for review and (admins) proposals. The sidebar dot counts these. | `BrainService::disputes(open)`; review due from the facts; `proposals()` with `bloat` rows left out. | Resolve a dispute (admins): Uphold retires the fact, Dismiss keeps it, an optional note. Re-confirm or Retire a due fact. Accept, Reject or Try on past events (`replay` over the last 30 days, reported as one sentence). |

## Who may do what

Core sends no per-fact permission flags. The host reads them: an admin is a caller whose overview came back with `scope: global`; a fact is governed by an admin, or by the signed-in person when it is `user` scoped to them. Governing actions (Edit fields, Erase, Resolve, the proposals, Everyone's recalls) are drawn only for those, and any refusal core still sends (`BrainError::Forbidden`) is drawn as a callout in plain words, never dropped.

## The fact detail

Opened beside the list (inspector, overlay or pushed page by size): the statement, where it came from and when, its typed fields by name, **Actions** (Confirm, Pin or Unpin, Dispute with a reason picked from three, Remove asked twice; for who governs it, Edit fields and Erase), **Why it is recalled** and the revision timeline. Edit fields draws an input per field the kind declares (`KindView.fields`): text, a date or a number with a hint, Yes or No for a flag; fields that name another subject (`entity`) are read only, standing in for the identity fields `KindView` does not list. Erase asks a second time and says the fact is deleted with its history and can never be recorded again.

## Adding a fact

**Add a fact** opens a form: the kind (from `kinds()`, by name), the subject's id (its kind is the kind's declared subject), then the kind's own fields as typed inputs. It is sent through `BrainService::enter` as a candidate in the signed-in person's own scope.

## Refresh

The page reads the overview, kinds, topics and disputes when it opens and whenever the Brain feed's fact counter moves; recalls when Activity is shown, the graph when Graph is shown. Every write bumps the feed, so the page settles on what core holds.

## Walk keys

Every control a walk presses has its own key, reported by `destinations/brain_parts.rs` through the driven window's row keys:

| Old key | New key |
|---------|---------|
| `brain-section-*` | unchanged in the pane and at compact; `brain-tabs` in the centre |
| `review-title` | `review-intro` |
| `brain-graph-hint` | `graph-intro` |
| `brain-recalls` (placeholder) | `brain-recalls` (the day list), `brain-recalls-empty`, `brain-recalls-loading` |
| `disputes-later`, `recall-open-*` placeholder rows | `dispute-*`, `recall-open-*` from core |

New keys: tabs `brain-panel-{overview,facts,graph,activity,review}`; header `brain-add`, form `brain-add-form`, `form-kind-<kind>`, `form-subject`, `form-field-<field>`, `form-send`, `form-cancel`; Overview `overview-intro`, `figure-{live,recalled,awaiting,disputed}`, `brain-overview-kinds`, `open-kind-<kind>`, `never-<kind>`, `never-open-<kind>`, `overview-empty`, `brain-overview-{loading,refused,failed,retry}`; Facts `facts-intro`, `brain-search`, `kind-filter-<kind>`, `filter-<status>`, `topic-filter-<topic>`, `brain-layout`, `brain-more`; Graph `graph-intro`, `graph-bar`, `graph-find`, `graph-depth`, `graph-layout`, `graph-fit`, `graph-filters`, `graph-kind-<kind>`, `graph-topic-<topic>`, `brain-graph-count`, `brain-graph-canvas`, `brain-graph-node-<kind>:<id>`, `brain-graph-empty`, `brain-graph-{loading,refused,failed,retry}`, inspector `subject-inspector`, `subject-fact-<fact>`, `subject-close`; Activity `activity-intro`, `brain-audience`, `recall-day-<date>`, `recall-<id>`, `recall-open-<id>`, `given-<fact>`, `wrong-<fact>`, `held-<n>`, `recalls-more`; Review `review-intro`, `brain-review-{disputes,due,proposals}`, `dispute-<id>`, `resolve-open-<id>`, `resolve-<id>`, `resolve-note`, `resolve-upheld`, `resolve-dismissed`, `resolve-cancel`, `resolve-refused`, `proposal-<id>`, `accept`, `reject`, `replay`, `replay-report`, `replay-close`; detail `act-edit`, `edit-fields`, `edit-field-<field>`, `edit-save`, `edit-cancel`, `edit-refused`, `act-erase`, `erase-ask`, `erase-yes`, `erase-no`.

## Kit gaps

- `ListRow` has no tooltip, so a row's absolute date goes in its accessible description rather than a hover tooltip.
- The page `Toolbar` holds one segmented control; the Graph's layout switch sits in its trailing actions slot.
- No debounced field exists in the kit or the hosts; the Facts search runs on Enter, as every other search field here does.
- `KindView` lists no identity fields; Edit fields treats `entity` fields as the read-only ones.
