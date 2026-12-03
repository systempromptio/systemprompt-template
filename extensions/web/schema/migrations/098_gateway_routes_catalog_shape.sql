-- Gateway routes take core's catalog route shape: each row stores the whole
-- `gateway.routes:` entry as `route` (id, label, description, models,
-- when, requires, deployments, strategy, context_fallbacks, alias).
--
-- A stored route converts when it maps: `model_pattern` becomes `models[0]`,
-- `provider` the first deployment (`<provider>/api`, the endpoint a
-- single-endpoint provider carries) and each `fallbacks[].provider` a further
-- deployment; `name` becomes `label`, and `id`, `description`, `when_match`
-- and `requires` carry over. A route with an `upstream_model` (its own or a
-- fallback's), `extra_headers`, `pricing` or `by_scope` has no catalog-route
-- equivalent: it is moved to `gateway_routes_legacy_archive`, never deleted.
-- The old columns are dropped only after the conversion.

DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
         WHERE table_schema = current_schema()
           AND table_name = 'gateway_routes'
           AND column_name = 'model_pattern'
    ) THEN
        CREATE TABLE IF NOT EXISTS gateway_routes_legacy_archive
            (LIKE gateway_routes INCLUDING DEFAULTS);
        ALTER TABLE gateway_routes_legacy_archive
            ADD COLUMN IF NOT EXISTS archived_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP;

        WITH unmappable AS (
            DELETE FROM gateway_routes g
             WHERE g.upstream_model IS NOT NULL
                OR g.extra_headers <> '{}'::jsonb
                OR g.pricing IS NOT NULL
                OR g.by_scope IS NOT NULL
                OR EXISTS (
                       SELECT 1 FROM jsonb_array_elements(g.fallbacks) f
                        WHERE f ? 'upstream_model'
                          AND f->>'upstream_model' IS NOT NULL
                   )
            RETURNING g.*
        )
        INSERT INTO gateway_routes_legacy_archive
              (id, position, name, description, model_pattern, provider, upstream_model,
               extra_headers, pricing, when_match, requires, fallbacks, by_scope,
               explicit_id, source, created_at, updated_at)
        SELECT id, position, name, description, model_pattern, provider, upstream_model,
               extra_headers, pricing, when_match, requires, fallbacks, by_scope,
               explicit_id, source, created_at, updated_at
          FROM unmappable;

        ALTER TABLE gateway_routes ADD COLUMN IF NOT EXISTS route JSONB;

        UPDATE gateway_routes g
           SET route = jsonb_strip_nulls(jsonb_build_object(
                   'id', g.id,
                   'label', g.name,
                   'description', g.description,
                   'models', jsonb_build_array(g.model_pattern),
                   'when', g.when_match,
                   'requires', g.requires,
                   'deployments',
                       jsonb_build_array(g.provider || '/api')
                       || COALESCE(
                              (SELECT jsonb_agg((f->>'provider') || '/api' ORDER BY n)
                                 FROM jsonb_array_elements(g.fallbacks) WITH ORDINALITY AS e(f, n)),
                              '[]'::jsonb)
               ));

        ALTER TABLE gateway_routes ALTER COLUMN route SET NOT NULL;

        ALTER TABLE gateway_routes
            DROP COLUMN name,
            DROP COLUMN description,
            DROP COLUMN model_pattern,
            DROP COLUMN provider,
            DROP COLUMN upstream_model,
            DROP COLUMN extra_headers,
            DROP COLUMN pricing,
            DROP COLUMN when_match,
            DROP COLUMN requires,
            DROP COLUMN fallbacks,
            DROP COLUMN by_scope,
            DROP COLUMN explicit_id;
    END IF;
END $$;
