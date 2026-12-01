-- Validate the five checks that migration 0021 added as NOT VALID (ADR-0230, ADR-0231, data-model.md sections 3.12 and 3.18).
-- VALIDATE CONSTRAINT takes a SHARE UPDATE EXCLUSIVE lock, so reads and writes continue.

ALTER TABLE parameter VALIDATE CONSTRAINT parameter_plc_symbol_format;
ALTER TABLE plc_connection VALIDATE CONSTRAINT plc_connection_shape;
ALTER TABLE plc_connection VALIDATE CONSTRAINT plc_connection_credentials;
ALTER TABLE plc_connection VALIDATE CONSTRAINT plc_connection_mode_value;
ALTER TABLE plc_connection VALIDATE CONSTRAINT plc_connection_rest_address;
