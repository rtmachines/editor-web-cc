-- Table machine_link_state: the link state of one machine (ADR-0227, design D5).
-- A new table has no rows, so the file rewrites and scans no existing table.
-- The file holds the triggers load_request_insert and load_request_transition.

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

-- Table load_request: the load requests of the adapter (ADR-0227, design D6).
CREATE TABLE load_request (
    -- The load form gives the id, so the table has no default (section 1.1).
    id                UUID PRIMARY KEY,
    machine_id        UUID NOT NULL REFERENCES machine (id),
    recipe_version_id UUID NOT NULL REFERENCES recipe_version (id),
    -- The content_sha256 of the approved version at the time of the request.
    content_sha256    TEXT NOT NULL,
    requested_by      UUID NOT NULL REFERENCES app_user (id),
    requested_at      TIMESTAMPTZ NOT NULL,
    -- requested_at + machine_link.claim_timeout (reliability.md 7.11).
    claim_deadline    TIMESTAMPTZ NOT NULL,
    -- The seven stored states. The triggers 4.15 and 4.16 check the pairs and the columns of each state.
    state             TEXT NOT NULL,
    claimed_by        UUID REFERENCES app_user (id),
    claimed_at        TIMESTAMPTZ,
    result_deadline   TIMESTAMPTZ,
    ended_at          TIMESTAMPTZ,
    released_by       UUID REFERENCES app_user (id),
    released_at       TIMESTAMPTZ,
    reported_at       TIMESTAMPTZ,
    -- The received body: the parsed body of the first result, never the raw text.
    received_outcome  TEXT,
    received_sha256   TEXT,
    received_reason   TEXT,
    received_written  TEXT,
    vendor_code       BIGINT,
    -- The stored outcome of failed.
    reason            TEXT,
    written           TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT load_request_state_value CHECK (
        state IN ('pending', 'claimed', 'succeeded', 'failed', 'cancelled', 'expired', 'released')
    ),
    -- Same grammar as recipe_version_hash_format (3.10).
    CONSTRAINT load_request_content_sha256_format CHECK (content_sha256 ~ '^[0-9a-f]{64}$'),
    CONSTRAINT load_request_received_sha256_format CHECK (received_sha256 ~ '^[0-9a-f]{64}$'),
    CONSTRAINT load_request_received_outcome_value CHECK (received_outcome IN ('succeeded', 'failed')),
    -- The eight reasons of the adapter (ADR-0227).
    CONSTRAINT load_request_received_reason_value CHECK (
        received_reason IN ('machine_not_ready', 'interlock_refused', 'plc_unreachable', 'write_failed',
                            'verify_failed', 'document_changed', 'adapter_restarted', 'other')
    ),
    -- The same reasons and hash_mismatch. Only the editor sets hash_mismatch.
    CONSTRAINT load_request_reason_value CHECK (
        reason IN ('machine_not_ready', 'interlock_refused', 'plc_unreachable', 'write_failed',
                   'verify_failed', 'document_changed', 'adapter_restarted', 'other', 'hash_mismatch')
    ),
    CONSTRAINT load_request_written_value CHECK (written IN ('none', 'partial', 'all', 'unknown')),
    CONSTRAINT load_request_received_written_value
        CHECK (received_written IN ('none', 'partial', 'all', 'unknown')),
    -- The range of u32.
    CONSTRAINT load_request_vendor_code_range CHECK (vendor_code BETWEEN 0 AND 4294967295)
);
CREATE INDEX load_request_machine_id_requested_at_idx ON load_request (machine_id, requested_at);
-- The last finished request of a machine. The expression is the finish time of a stored final state.
-- A request in the stored state pending or claimed has no finish time here. The read GetMachineLink
-- adds the overdue pending request from the partial unique index below (section 3.20).
CREATE INDEX load_request_machine_id_finished_at_idx ON load_request (
    machine_id,
    (CASE state
         WHEN 'succeeded' THEN reported_at
         WHEN 'failed' THEN reported_at
         WHEN 'cancelled' THEN ended_at
         WHEN 'expired' THEN ended_at
         WHEN 'released' THEN released_at
     END) DESC,
    requested_at DESC,
    id DESC
) WHERE state IN ('succeeded', 'failed', 'cancelled', 'expired', 'released');
CREATE INDEX load_request_recipe_version_id_idx ON load_request (recipe_version_id);
CREATE INDEX load_request_requested_by_idx ON load_request (requested_by);
CREATE INDEX load_request_claimed_by_idx ON load_request (claimed_by);
CREATE INDEX load_request_released_by_idx ON load_request (released_by);
-- One active request per machine. A claimed request that the adapter lost is still active.
CREATE UNIQUE INDEX load_request_machine_id_active_unique ON load_request (machine_id)
    WHERE state IN ('pending', 'claimed');
CREATE TRIGGER load_request_set_updated_at
    BEFORE UPDATE ON load_request FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Grants of data-model.md section 5.2 for load_request (ADR-0227). The default privilege of migration
-- 0003 already gives SELECT. This file states it again.
-- No grant means denied:
--   load_request : no UPDATE of the identity columns, created_at, or updated_at. No DELETE, no TRUNCATE
GRANT SELECT, INSERT ON load_request TO recipe_app;
GRANT UPDATE (state, claimed_by, claimed_at, result_deadline, ended_at, released_by, released_at,
              reported_at, received_outcome, received_sha256, received_reason, received_written,
              vendor_code, reason, written) ON load_request TO recipe_app;

-- Trigger load_request_insert: a new load request is pending and has no later column (data-model.md section 4.15).
CREATE FUNCTION load_request_insert() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_machine UUID;
BEGIN
    IF NEW.state IS DISTINCT FROM 'pending'
       OR NEW.claimed_by IS NOT NULL
       OR NEW.claimed_at IS NOT NULL
       OR NEW.result_deadline IS NOT NULL
       OR NEW.ended_at IS NOT NULL
       OR NEW.released_by IS NOT NULL
       OR NEW.released_at IS NOT NULL
       OR NEW.reported_at IS NOT NULL
       OR NEW.received_outcome IS NOT NULL
       OR NEW.received_sha256 IS NOT NULL
       OR NEW.received_reason IS NOT NULL
       OR NEW.received_written IS NOT NULL
       OR NEW.vendor_code IS NOT NULL
       OR NEW.reason IS NOT NULL
       OR NEW.written IS NOT NULL
    THEN
        RAISE EXCEPTION 'E-LNK-031 new load request % is not a pending request without a later column', NEW.id
            USING ERRCODE = 'check_violation';
    END IF;

    SELECT r.machine_id INTO v_machine
    FROM recipe_version v JOIN recipe r ON r.id = v.recipe_id
    WHERE v.id = NEW.recipe_version_id;

    IF v_machine IS DISTINCT FROM NEW.machine_id THEN
        RAISE EXCEPTION 'E-LNK-032 version % is not a version of machine %', NEW.recipe_version_id, NEW.machine_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER load_request_insert
    BEFORE INSERT ON load_request
    FOR EACH ROW EXECUTE FUNCTION load_request_insert();

-- Trigger load_request_transition: the legal transitions, the columns of each state, and the lease (data-model.md section 4.16).
CREATE FUNCTION load_request_transition() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_claimant_set   BOOLEAN;
    v_claimant_empty BOOLEAN;
    v_release_set    BOOLEAN;
    v_release_empty  BOOLEAN;
    v_result_empty   BOOLEAN;
BEGIN
    IF NEW.id IS DISTINCT FROM OLD.id
       OR NEW.machine_id IS DISTINCT FROM OLD.machine_id
       OR NEW.recipe_version_id IS DISTINCT FROM OLD.recipe_version_id
       OR NEW.content_sha256 IS DISTINCT FROM OLD.content_sha256
       OR NEW.requested_by IS DISTINCT FROM OLD.requested_by
       OR NEW.requested_at IS DISTINCT FROM OLD.requested_at
       OR NEW.claim_deadline IS DISTINCT FROM OLD.claim_deadline
    THEN
        RAISE EXCEPTION 'E-LNK-033 identity of load request % cannot change', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;

    IF (   (OLD.state = 'pending'  AND NEW.state IN ('claimed', 'cancelled', 'expired'))
        OR (OLD.state = 'claimed'  AND NEW.state IN ('claimed', 'succeeded', 'failed', 'released'))
        OR (OLD.state = 'released' AND NEW.state IN ('succeeded', 'failed'))) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-030 load request % cannot change from % to %', OLD.id, OLD.state, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    IF (OLD.claimed_by IS NOT NULL AND NEW.claimed_by IS DISTINCT FROM OLD.claimed_by)
       OR (OLD.claimed_at IS NOT NULL AND NEW.claimed_at IS DISTINCT FROM OLD.claimed_at)
       OR (OLD.released_by IS NOT NULL AND NEW.released_by IS DISTINCT FROM OLD.released_by)
       OR (OLD.released_at IS NOT NULL AND NEW.released_at IS DISTINCT FROM OLD.released_at)
    THEN
        RAISE EXCEPTION 'E-LNK-037 claim or release of load request % cannot change after it is set', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;

    v_claimant_set := NEW.claimed_by IS NOT NULL AND NEW.claimed_at IS NOT NULL
                      AND NEW.result_deadline IS NOT NULL;
    v_claimant_empty := NEW.claimed_by IS NULL AND NEW.claimed_at IS NULL AND NEW.result_deadline IS NULL;
    v_release_set := NEW.released_by IS NOT NULL AND NEW.released_at IS NOT NULL;
    v_release_empty := NEW.released_by IS NULL AND NEW.released_at IS NULL;

    IF (CASE NEW.state
            WHEN 'claimed' THEN v_claimant_set AND v_release_empty
            WHEN 'released' THEN v_claimant_set AND v_release_set
            WHEN 'succeeded' THEN v_claimant_set AND (v_release_set OR v_release_empty)
            WHEN 'failed' THEN v_claimant_set AND (v_release_set OR v_release_empty)
            ELSE v_claimant_empty AND v_release_empty
        END
        AND (OLD.state = 'claimed' AND NEW.state = 'released'
             OR (NEW.released_by IS NOT DISTINCT FROM OLD.released_by
                 AND NEW.released_at IS NOT DISTINCT FROM OLD.released_at))) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-034 claim, result deadline, or release of load request % does not fit state %',
            OLD.id, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    v_result_empty := NEW.reported_at IS NULL AND NEW.received_outcome IS NULL
                      AND NEW.received_sha256 IS NULL AND NEW.received_reason IS NULL
                      AND NEW.received_written IS NULL AND NEW.vendor_code IS NULL
                      AND NEW.reason IS NULL AND NEW.written IS NULL;

    IF (CASE NEW.state
            WHEN 'pending' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'claimed' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'released' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'cancelled' THEN v_result_empty AND NEW.ended_at IS NOT NULL
            WHEN 'expired' THEN v_result_empty AND NEW.ended_at IS NOT NULL
            WHEN 'succeeded' THEN
                NEW.ended_at IS NULL
                AND NEW.reported_at IS NOT NULL
                AND NEW.received_outcome = 'succeeded'
                AND NEW.received_sha256 = NEW.content_sha256
                AND NEW.received_reason IS NULL AND NEW.received_written IS NULL
                AND NEW.vendor_code IS NULL AND NEW.reason IS NULL AND NEW.written IS NULL
            WHEN 'failed' THEN
                NEW.ended_at IS NULL
                AND NEW.reported_at IS NOT NULL
                AND ((NEW.received_outcome = 'failed'
                      AND NEW.received_sha256 IS NULL
                      AND NEW.received_reason IS NOT NULL
                      AND NEW.received_written IS NOT NULL
                      AND NEW.reason = NEW.received_reason
                      AND NEW.written = NEW.received_written)
                     OR (NEW.received_outcome = 'succeeded'
                         AND NEW.received_sha256 IS NOT NULL
                         AND NEW.received_sha256 <> NEW.content_sha256
                         AND NEW.received_reason IS NULL AND NEW.received_written IS NULL
                         AND NEW.vendor_code IS NULL
                         AND NEW.reason = 'hash_mismatch' AND NEW.written = 'all'))
            ELSE FALSE
        END) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-035 result or end time of load request % does not fit state %',
            OLD.id, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    IF (NEW.result_deadline IS DISTINCT FROM OLD.result_deadline
        AND NOT (OLD.state IN ('pending', 'claimed') AND NEW.state = 'claimed'))
       OR (OLD.state = 'claimed' AND NEW.state = 'claimed'
           AND NEW.result_deadline < OLD.result_deadline)
    THEN
        RAISE EXCEPTION 'E-LNK-036 result deadline of load request % cannot change in this way', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER load_request_transition
    BEFORE UPDATE ON load_request
    FOR EACH ROW EXECUTE FUNCTION load_request_transition();
