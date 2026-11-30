// Derived tables the console lists read instead of the raw planes.
//
// The analysis pages list conversations from `conversation_facts`, which the
// `conversation_rollup` job keeps current. The job only folds in rows stamped
// after its watermark, and the declarative dataset is stamped days in the
// past, so it would never pick these contexts up. Calling the same SQL
// function the job calls, scoped to the e2e contexts, derives their facts the
// way production does without touching anyone else's rows.
import type { Client } from 'pg';
import { ID } from './kit';
import { CONTEXT_COUNT } from './traffic';

export async function seedDerived(db: Client) {
  const contexts = Array.from({ length: CONTEXT_COUNT }, (_, n) => ID.context(n));
  await db.query('SELECT refresh_conversation_facts($1::TEXT[])', [contexts]);
}
