# The Brain page

The Brain is core's team memory of facts. The desktop shows it as one page on the kit's page scaffold (`components::page::Page`): a header with the title, the line "What your team's agents know, where it came from and whether it is used" and an **Add a fact** action, then five tabs. Views live in `extensions/ui/crates/ui-views/src/brain/`; the host wiring in `extensions/ui/hosts/desktop/src/live/destinations/brain*.rs`.

| Tab | What it is for | Data source | Actions | Awaiting core |
|-----|----------------|-------------|---------|---------------|
| Overview | How much the team knows and whether it is used: live facts, used in 30 days, awaiting review, disputed, and a table of kinds (facts, times recalled, cited rate, corrected rate, review due, use). Activating a kind opens Facts filtered to it. | Derived by the host from the loaded facts (`BrainOverview::from_facts`); kinds named by open `bloat` analysis proposals are flagged "Never recalled". | Open a kind. | Usage columns (recalled, cited, corrected, used in 30 days) read "Not measured yet" until `/overview` and `/kinds` land. |
| Facts | Find and act on facts. Toolbar: search, kind multiselect, status chips with translated names, list or cards. Facts are grouped by kind under a section header with a count. | `BrainService::facts` (`FactListing`), paged with Load more. | Open a fact; Confirm, Pin or Unpin, Remove (asked twice) on a card. | Server-side search (`/search`). |
| Graph | The facts around their subjects and topics, at full width; a node opens the same fact detail. | The loaded facts (`graph_model`). | Select a fact. | Core's real subject links (`/graph`). |
| Activity | What the Brain gave each agent run: recalls by day with the client, the session, what was given (cited or ignored) and what was held back with the reason in plain words. Admins switch between Mine and Everyone. | `brain_review::recalls()` returns `CoreRead::NotAvailable`, so the tab says "Recall history arrives with the next core update". | That was wrong (disputes the fact). | `/recalls`; replacing the body of `recalls()` is the whole change. |
| Review | What needs a decision: disputes, facts out of date or due for review, and proposals. The sidebar dot counts these items only. | Disputes this window opened; stale or review-due facts from the loaded facts; open proposals from `BrainService::proposals` with `bloat` analysis rows left out (they become Overview's never-recalled flags). | Re-confirm, Retire (asked twice); Accept or Reject a proposal, each with one sentence on what accepting does for a configuration change or for fact changes. | The full list of disputes (`/disputes`) and resolving one. |

## The fact detail

Opened beside the list (inspector, overlay or pushed page by size): the statement, where it came from and when, its typed fields, **Actions** (Confirm, Pin or Unpin, Dispute with a reason picked from three, Remove asked twice), **Why it is recalled** (the reason recall would hold it back, in words, and the terms of its rank, read from `BrainService::why`) and the revision timeline.

## Adding a fact

**Add a fact** opens a form: a kind (from the kinds loaded), a subject as `kind:id` and the statement. It is sent through `BrainService::enter` as a candidate in the signed-in person's own scope, with the statement as the `statement` field; the instance's kind declaration decides whether it is taken.

## Not wired yet

`BrainService` (core `systemprompt-harness`) has no wrapper for the client's `erase`, `edit_fields`, `resolve_dispute` or `replay`, and the host knows no role, so Erase, Edit fields, Resolve and Replay are not drawn. Each needs a one-line service method in core before the page can offer it.
