-- One snapshot and one numeric aggregation for rows, KPIs and pagination.
-- The caller passes the candidate contexts (core's request aggregate) as $15
-- and each candidate's models as the $16/$17 pairs; date and identity
-- predicates select candidates, never truncate their turns.
WITH candidates AS MATERIALIZED (
    SELECT $15::text[] AS ids
), f AS MATERIALIZED (
    SELECT r.*, r.total_input_tokens + r.total_output_tokens AS total_tokens
    FROM candidates c CROSS JOIN LATERAL conversation_metrics_for(c.ids) r
    WHERE ($1::text IS NULL OR r.user_id = $1)
      AND ($2::text[] IS NULL OR r.user_id = ANY($2))
      AND ($3::text IS NULL OR r.model = $3)
      AND ($4::text IS NULL OR r.display_name ILIKE $4 OR r.context_id ILIKE $4
           OR r.user_id ILIKE $4 OR conversation_title(r.context_id, r.client_session_id) ILIKE $4)
      AND ($5::timestamptz IS NULL OR r.last_at >= $5)
      AND ($6::timestamptz IS NULL OR r.last_at < $6)
      AND ($7::boolean OR r.turn_count > 0)
      AND (NOT $8::boolean OR r.error_count > 0)
), totals AS (
    SELECT COUNT(*)::bigint AS conversations, COUNT(DISTINCT user_id)::bigint AS users,
           COALESCE(SUM(turn_count), 0)::bigint AS turns,
           COALESCE(SUM(side_call_count), 0)::bigint AS side_calls,
           COALESCE(SUM(tool_call_count), 0)::bigint AS tool_calls,
           COUNT(*) FILTER (WHERE error_count > 0)::bigint AS error_conversations,
           COALESCE(SUM(total_tokens), 0)::bigint AS total_tokens,
           COALESCE(SUM(total_cost_microdollars), 0)::bigint AS total_cost_microdollars,
           COALESCE(SUM(side_call_cost_microdollars), 0)::bigint AS side_call_cost_microdollars
    FROM f
), user_page AS MATERIALIZED (
    SELECT r.*, ROW_NUMBER() OVER (ORDER BY CASE WHEN $9 = 'activity' AND $10::boolean THEN r.last_at END DESC NULLS LAST,
        CASE WHEN $9 = 'activity' AND NOT $10::boolean THEN r.last_at END ASC NULLS LAST,
        CASE WHEN $9 = 'turns' AND $10::boolean THEN r.turn_count END DESC,
        CASE WHEN $9 = 'turns' AND NOT $10::boolean THEN r.turn_count END ASC,
        CASE WHEN $9 = 'tokens' AND $10::boolean THEN r.total_tokens END DESC,
        CASE WHEN $9 = 'tokens' AND NOT $10::boolean THEN r.total_tokens END ASC,
        CASE WHEN $9 = 'cost' AND $10::boolean THEN r.total_cost_microdollars END DESC,
        CASE WHEN $9 = 'cost' AND NOT $10::boolean THEN r.total_cost_microdollars END ASC, r.user_id) AS position
    FROM (
        SELECT user_id, MAX(display_name) AS display_name,
               COUNT(*)::bigint AS conversation_count, SUM(turn_count)::bigint AS turn_count,
               SUM(side_call_count)::bigint AS side_call_count,
               SUM(total_tokens)::bigint AS total_tokens,
               SUM(total_cost_microdollars)::bigint AS total_cost_microdollars, MAX(last_at) AS last_at
        FROM f WHERE $13::boolean AND NOT $14::boolean AND user_id IS NOT NULL GROUP BY user_id
    ) r
    ORDER BY CASE WHEN $9 = 'activity' AND $10::boolean THEN r.last_at END DESC NULLS LAST,
        CASE WHEN $9 = 'activity' AND NOT $10::boolean THEN r.last_at END ASC NULLS LAST,
        CASE WHEN $9 = 'turns' AND $10::boolean THEN r.turn_count END DESC,
        CASE WHEN $9 = 'turns' AND NOT $10::boolean THEN r.turn_count END ASC,
        CASE WHEN $9 = 'tokens' AND $10::boolean THEN r.total_tokens END DESC,
        CASE WHEN $9 = 'tokens' AND NOT $10::boolean THEN r.total_tokens END ASC,
        CASE WHEN $9 = 'cost' AND $10::boolean THEN r.total_cost_microdollars END DESC,
        CASE WHEN $9 = 'cost' AND NOT $10::boolean THEN r.total_cost_microdollars END ASC, r.user_id LIMIT $11 OFFSET $12
), selected AS MATERIALIZED (
    (SELECT r.*, ROW_NUMBER() OVER (ORDER BY CASE WHEN $9 = 'activity' AND $10::boolean THEN r.last_at END DESC NULLS LAST,
        CASE WHEN $9 = 'activity' AND NOT $10::boolean THEN r.last_at END ASC NULLS LAST,
        CASE WHEN $9 = 'turns' AND $10::boolean THEN r.turn_count END DESC,
        CASE WHEN $9 = 'turns' AND NOT $10::boolean THEN r.turn_count END ASC,
        CASE WHEN $9 = 'tokens' AND $10::boolean THEN r.total_tokens END DESC,
        CASE WHEN $9 = 'tokens' AND NOT $10::boolean THEN r.total_tokens END ASC,
        CASE WHEN $9 = 'cost' AND $10::boolean THEN r.total_cost_microdollars END DESC,
        CASE WHEN $9 = 'cost' AND NOT $10::boolean THEN r.total_cost_microdollars END ASC, r.context_id) AS position
     FROM f r WHERE NOT $13::boolean AND NOT $14::boolean
     ORDER BY CASE WHEN $9 = 'activity' AND $10::boolean THEN r.last_at END DESC NULLS LAST,
        CASE WHEN $9 = 'activity' AND NOT $10::boolean THEN r.last_at END ASC NULLS LAST,
        CASE WHEN $9 = 'turns' AND $10::boolean THEN r.turn_count END DESC,
        CASE WHEN $9 = 'turns' AND NOT $10::boolean THEN r.turn_count END ASC,
        CASE WHEN $9 = 'tokens' AND $10::boolean THEN r.total_tokens END DESC,
        CASE WHEN $9 = 'tokens' AND NOT $10::boolean THEN r.total_tokens END ASC,
        CASE WHEN $9 = 'cost' AND $10::boolean THEN r.total_cost_microdollars END DESC,
        CASE WHEN $9 = 'cost' AND NOT $10::boolean THEN r.total_cost_microdollars END ASC, r.context_id LIMIT $11 OFFSET $12)
    UNION ALL
    SELECT preview.*, u.position FROM user_page u
    CROSS JOIN LATERAL (
        SELECT r.* FROM f r WHERE r.user_id = u.user_id
        ORDER BY r.last_at DESC NULLS LAST, r.context_id LIMIT 3
    ) preview
), enriched AS MATERIALIZED (
    SELECT s.*, conversation_title(s.context_id, s.client_session_id) AS title FROM selected s
), user_models AS MATERIALIZED (
    SELECT f.user_id, jsonb_agg(DISTINCT mp.model ORDER BY mp.model) AS models
    FROM UNNEST($16::text[], $17::text[]) AS mp(context_id, model)
    JOIN f ON f.context_id = mp.context_id
    WHERE f.user_id IN (SELECT user_id FROM user_page)
    GROUP BY f.user_id
), summaries AS (
    SELECT u.*, COALESCE(m.models, '[]'::jsonb) AS models,
    (SELECT to_jsonb(e) FROM enriched e WHERE e.user_id = u.user_id
     ORDER BY e.last_at DESC NULLS LAST, e.context_id LIMIT 1) AS latest
    FROM user_page u LEFT JOIN user_models m ON m.user_id = u.user_id
)
SELECT jsonb_build_object(
    'conversations', COALESCE((SELECT jsonb_agg(to_jsonb(e) ORDER BY e.position, e.last_at DESC NULLS LAST, e.context_id) FROM enriched e), '[]'::jsonb),
    'user_summaries', COALESCE((SELECT jsonb_agg(to_jsonb(s) ORDER BY s.position) FROM summaries s), '[]'::jsonb),
    'totals', (SELECT to_jsonb(t) FROM totals t)
) AS "payload!: Json<ConversationPageWire>",
    ARRAY(SELECT context_id FROM enriched) AS "context_ids!: Vec<ContextId>"
