-- Table machine_link_state: the link state of one machine (ADR-0227, design D5).
-- A new table has no rows, so the file rewrites and scans no existing table.
-- Tasks 4.2 to 4.4 add the table load_request, its grants, and two triggers in this file.

CREATE TABLE machine_link_state (
    -- One row per machine. The primary key also serves as the index of the foreign key.
    machine_id       UUID PRIMARY KEY REFERENCES machine (id),
    state            TEXT NOT NULL,
    -- The run of the adapter and the number of the report in that run.
    run_id           UUID NOT NULL,
    seq              BIGINT NOT NULL,
    -- The loaded recipe of the report. All three columns are NULL when the adapter does not know it.
    loaded_reference TEXT,
    loaded_version   INTEGER,
    loaded_sha256    TEXT,
    reported_by      UUID NOT NULL REFERENCES app_user (id),
    -- Time of the last applied report. It also serves as updated_at (section 1.1).
    received_at      TIMESTAMPTZ NOT NULL,
    CONSTRAINT machine_link_state_state_value
        CHECK (state IN ('ready_for_changeover', 'running', 'stopped', 'fault')),
    CONSTRAINT machine_link_state_seq_nonnegative CHECK (seq >= 0),
    CONSTRAINT machine_link_state_loaded_all_or_none CHECK (
        (loaded_reference IS NULL AND loaded_version IS NULL AND loaded_sha256 IS NULL)
        OR (loaded_reference IS NOT NULL AND loaded_version IS NOT NULL AND loaded_sha256 IS NOT NULL)
    ),
    -- Same pattern as recipe_reference_format (3.9).
    CONSTRAINT machine_link_state_loaded_reference_format
        CHECK (loaded_reference ~ '^[A-Z0-9][A-Z0-9_-]{0,49}$'),
    CONSTRAINT machine_link_state_loaded_version_positive CHECK (loaded_version >= 1),
    -- Same grammar as recipe_version_hash_format (3.10).
    CONSTRAINT machine_link_state_loaded_sha256_format CHECK (loaded_sha256 ~ '^[0-9a-f]{64}$')
);
CREATE INDEX machine_link_state_reported_by_idx ON machine_link_state (reported_by);

-- Grants of data-model.md section 5.2 (ADR-0227). The default privilege of migration 0003 already
-- gives SELECT. This file states it again.
GRANT SELECT, INSERT ON machine_link_state TO recipe_app;
-- Updates: every column except machine_id. The upsert of ReportMachineState sets all of them.
-- No grant means denied:
--   machine_link_state : no UPDATE of machine_id, no DELETE, no TRUNCATE
GRANT UPDATE (state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, reported_by,
              received_at) ON machine_link_state TO recipe_app;
