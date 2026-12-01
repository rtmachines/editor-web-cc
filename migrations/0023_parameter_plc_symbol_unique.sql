-- no-transaction
CREATE UNIQUE INDEX CONCURRENTLY parameter_plc_symbol_ci_unique ON parameter (recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL;
