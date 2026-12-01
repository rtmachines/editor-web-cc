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

-- Part 2. The plc_connection checks (ADR-0230, data-model.md section 3.18).
-- Each changed check is dropped and added again as NOT VALID, as 0009 does for app_user. The new
-- check plc_connection_rest_address is also NOT VALID. No existing row can break a new rule,
-- because the old rules are narrower, so the file scans no table under an exclusive lock.
-- Migration 0022 runs VALIDATE CONSTRAINT on the four checks and on parameter_plc_symbol_format.

-- An S7 row in the mode OpcUa has the endpoint columns and db_number, and no rack and no slot.
ALTER TABLE plc_connection DROP CONSTRAINT plc_connection_shape;
ALTER TABLE plc_connection ADD CONSTRAINT plc_connection_shape CHECK (
    (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500')
        AND rack IS NOT NULL AND slot IS NOT NULL AND db_number IS NOT NULL
        AND port IS NULL AND address IS NULL AND comm_mode IS NULL)
    OR (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500')
        AND comm_mode IS NOT NULL AND port IS NOT NULL AND address IS NOT NULL
        AND db_number IS NOT NULL AND rack IS NULL AND slot IS NULL)
    OR (plc_platform IN ('CodesysIec', 'TwinCat3')
        AND port IS NOT NULL AND address IS NOT NULL AND comm_mode IS NOT NULL
        AND rack IS NULL AND slot IS NULL AND db_number IS NULL)
) NOT VALID;

-- RestApi takes the rule of Ads: the login and the ciphertext both, or neither.
ALTER TABLE plc_connection DROP CONSTRAINT plc_connection_credentials;
ALTER TABLE plc_connection ADD CONSTRAINT plc_connection_credentials CHECK (
    (login IS NULL) = (password_sealed IS NULL)
    AND CASE
        WHEN comm_mode IN ('OpcUa', 'CodesysV3') THEN login IS NOT NULL
        WHEN comm_mode IN ('Ads', 'RestApi') THEN true
        ELSE login IS NULL
    END
) NOT VALID;

-- OpcUa on an S7 platform, and RestApi on CodesysIec and TwinCat3.
ALTER TABLE plc_connection DROP CONSTRAINT plc_connection_mode_value;
ALTER TABLE plc_connection ADD CONSTRAINT plc_connection_mode_value CHECK (
    comm_mode IS NULL
    OR (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500') AND comm_mode = 'OpcUa')
    OR (plc_platform = 'CodesysIec'
        AND comm_mode IN ('OpcUa', 'CodesysV3', 'ModbusTcp', 'RestApi'))
    OR (plc_platform = 'TwinCat3' AND comm_mode IN ('Ads', 'OpcUa', 'ModbusTcp', 'RestApi'))
) NOT VALID;

-- The address of RestApi is a base URL of the grammar of ADR-0230 (i).
ALTER TABLE plc_connection ADD CONSTRAINT plc_connection_rest_address CHECK (
    comm_mode IS DISTINCT FROM 'RestApi'
    OR (address ~ '^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$'
        AND (substring(address from '^https?://([^:/]+)') ~ '^((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.){3}(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])$'
            OR (substring(address from '^https?://([^:/]+)') !~ '^[0-9.]+$'
                AND substring(address from '^https?://([^:/]+)') ~ '^[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?)*$')))
) NOT VALID;
