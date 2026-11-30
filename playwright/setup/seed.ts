// Idempotent e2e seed: principals, tokens, and a
// declarative demo dataset placed at fixed offsets from the instant the seed
// started.
//
// Every row this script owns carries an `e2e-` id prefix or an `@e2e.local`
// email; `--reset` deletes exactly those rows (children before parents) and
// nothing else — never TRUNCATE, never a developer's data. Safe to run
// repeatedly: every statement upserts.
//
// The dataset itself lives in setup/seed/*.ts; this file is the connection, the
// order, and the reset. Column shapes mirror tests/contract/admin/src/seed.rs
// and the declarative schema under extensions/web/schema/ (plus core's own
// schema for the shared tables) — if an insert breaks, diff against those first.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Client } from 'pg';
import { seedDerived } from './seed/derived';
import { seedGovernance } from './seed/governance';
import { seedPrincipals } from './seed/principals';
import { seedTokens } from './seed/tokens';
import { seedTraffic } from './seed/traffic';

const REPO = join(__dirname, '..', '..');

export { E2E, E2E_SESSIONS, DEPARTMENT_OF } from './seed/principals';
export { T0 } from './seed/kit';

export function databaseUrl(): string {
  if (process.env.E2E_DATABASE_URL) return process.env.E2E_DATABASE_URL;
  const secrets = JSON.parse(
    readFileSync(join(REPO, '.systemprompt', 'profiles', process.env.FLAVOUR ?? 'full', 'secrets.json'), 'utf8'),
  );
  if (!secrets.database_url) throw new Error('no database_url in the flavour profile secrets.json');
  return secrets.database_url;
}

// Every e2e account, whichever way it was keyed. A spec that creates a user
// through the console gets a generated id and an `@e2e.local` email, so the
// email is the predicate that also catches those.
const E2E_USER_IDS = `SELECT id FROM users WHERE email LIKE '%@e2e.local'`;
const E2E_REQUEST_IDS = `SELECT id FROM ai_requests WHERE user_id IN (${E2E_USER_IDS})`;

// Every predicate is anchored to the e2e prefix; deleteTree clears the rows
// that reference them first, in the order the foreign keys dictate.
//
// The `departments` rows are deliberately NOT deleted: a developer may have
// hand-assigned a real user to Engineering, and the assignments (all on
// `e2e-%` profiles) are what this seed actually owns. The department rows are
// upserted on every run, so they cannot drift.
const RESET_TARGETS: [table: string, where: string][] = [
  ['user_api_keys', `user_id IN (${E2E_USER_IDS})`],
  ['conversation_facts', `context_id LIKE 'e2e00000-dc7c-%'`],
  ['ai_request_tool_calls', `id LIKE 'e2e-%'`],
  ['ai_safety_findings', `id LIKE 'e2e-%'`],
  ['approval_requests', `call_id LIKE 'e2e-%'`],
  ['mcp_tool_executions', `mcp_execution_id LIKE 'e2e-%'`],
  ['mcp_sessions', `session_id LIKE 'e2e-%'`],
  // Only rules a spec minted itself. Rules declared in services/ are ingested
  // at boot and never carry an e2e- id, so this cannot revoke a real grant.
  ['access_control_rules', `id LIKE 'e2e-rule-%'`],
  ['session_analyses', `session_id LIKE 'e2e-%'`],
  ['session_ratings', `session_id LIKE 'e2e-%'`],
  ['session_entity_links', `session_id LIKE 'e2e-%'`],
  ['skill_ratings', `id LIKE 'e2e-%'`],
  ['plugin_usage_daily', `id LIKE 'e2e-%'`],
  ['plugin_session_summaries', `id LIKE 'e2e-%'`],
  ['plugin_usage_events', `id LIKE 'e2e-%'`],
  ['governance_decisions', `id LIKE 'e2e-%'`],
  ['ai_requests', `id LIKE 'e2e-%' OR user_id IN (${E2E_USER_IDS})`],
  ['user_contexts', `context_id LIKE 'e2e00000-dc7c-%' OR user_id IN (${E2E_USER_IDS})`],
  ['secret_audit_log', `id LIKE 'e2e-%'`],
  ['user_sessions', `session_id LIKE 'e2e-%' OR user_id IN (${E2E_USER_IDS})`],
  ['user_profile_ext', `user_id IN (${E2E_USER_IDS})`],
  ['users', `email LIKE '%@e2e.local'`],
];

// Every foreign key that would refuse the delete of a parent row: NO ACTION
// or RESTRICT. CASCADE, SET NULL and SET DEFAULT keys resolve themselves.
type Fk = { child: string; childCols: string[]; parentCols: string[] };
async function blockingFks(db: Client, table: string): Promise<Fk[]> {
  const { rows } = await db.query<{ child: string; child_cols: string[]; parent_cols: string[] }>(
    `SELECT c.conrelid::regclass::text AS child,
            array(SELECT a.attname FROM unnest(c.conkey) WITH ORDINALITY k(n, i)
                  JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = k.n ORDER BY k.i)::text[] AS child_cols,
            array(SELECT a.attname FROM unnest(c.confkey) WITH ORDINALITY k(n, i)
                  JOIN pg_attribute a ON a.attrelid = c.confrelid AND a.attnum = k.n ORDER BY k.i)::text[] AS parent_cols
       FROM pg_constraint c
      WHERE c.contype = 'f' AND c.confdeltype IN ('a', 'r')
        AND c.confrelid = to_regclass($1) AND c.conrelid <> c.confrelid`,
    [table],
  );
  return rows.map((r) => ({ child: r.child, childCols: r.child_cols, parentCols: r.parent_cols }));
}

const cols = (names: string[]) => names.map((n) => `"${n}"`).join(', ');

// Deletes the rows of `table` matching `where`, after first deleting, the same
// way, every row of any table whose foreign key points at them. The order comes
// from the catalogue, so a table a core release adds is covered without an
// edit here, and only rows hanging off e2e rows are touched.
async function deleteTree(db: Client, table: string, where: string, path: string[] = []): Promise<void> {
  if (path.includes(table)) return;
  for (const fk of await blockingFks(db, table)) {
    await deleteTree(
      db,
      fk.child,
      `(${cols(fk.childCols)}) IN (SELECT ${cols(fk.parentCols)} FROM ${table} WHERE ${where})`,
      [...path, table],
    );
  }
  await db.query(`DELETE FROM ${table} WHERE ${where}`);
}

async function reset(db: Client) {
  for (const [table, where] of RESET_TARGETS) {
    // A few side tables are optional on an older database (such as
    // secret_audit_log); a missing table must not abort the reset.
    const { rows } = await db.query<{ t: string | null }>('SELECT to_regclass($1)::text AS t', [table]);
    if (rows[0].t) await deleteTree(db, table, where);
  }
}

export async function seed(opts: { reset?: boolean } = {}): Promise<void> {
  const db = new Client({ connectionString: databaseUrl() });
  await db.connect();
  try {
    if (opts.reset) await reset(db);
    await seedPrincipals(db);
    await seedTokens(db);
    await seedTraffic(db);
    await seedGovernance(db);
    await seedDerived(db);
  } finally {
    await db.end();
  }
}

if (require.main === module) {
  seed({ reset: process.argv.includes('--reset') })
    .then(() => console.log('e2e seed complete'))
    .catch((e) => {
      console.error('e2e seed failed:', e.message);
      console.error(e.stack);
      process.exit(1);
    });
}
