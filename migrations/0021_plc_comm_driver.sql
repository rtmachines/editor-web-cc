-- PLC symbol of a parameter and the communication modes of a connection record (ADR-0230, ADR-0231).
-- This is the expand step. Migration 0022 runs VALIDATE CONSTRAINT on the checks that this file adds.
-- Migration 0023 builds the unique index of the symbol.

-- Part 1. The PLC symbol of a parameter (ADR-0231, data-model.md sections 3.12 and 5.2).
-- The column has no default, so ADD COLUMN rewrites no table (ADR-0084 (d)). Each stored parameter
-- has no symbol. A previous release that still runs writes no symbol. The NOT VALID check scans no table.

ALTER TABLE parameter ADD COLUMN plc_symbol TEXT;

-- PlcSymbol: 1 to 255 printable ASCII characters, no space at either end.
ALTER TABLE parameter ADD CONSTRAINT parameter_plc_symbol_format CHECK (
    plc_symbol IS NULL OR plc_symbol ~ '^[!-~](?:[ -~]{0,253}[!-~])?$'
) NOT VALID;

GRANT UPDATE (plc_symbol) ON parameter TO recipe_app;

-- Part 2. The plc_connection checks (ADR-0230, data-model.md section 3.18). Task 4.2 writes this part.
