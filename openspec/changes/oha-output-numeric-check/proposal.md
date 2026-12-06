# Proposal: numeric validity of the oha output

## Why

The flood check of the job `load` accepts some outputs of `oha` with a negative time or an infinite rate (R30, R31).

- A time with a negative sign below the smallest float becomes `-0.0`. The check tests `value < 0` and accepts it. A passed report can then show `"p99_seconds": -0.0`.
- `json.loads` reads the integer token `-0` as `0`. The sign is lost before any rule runs.
- A total time of `1e-307` gives an infinite login rate. The check then cannot write its JSON report.

ADR-0240 (Risks) gives these defects to a later change. `oha` does not write such an output, so the severity is low.

## What Changes

- A time with a negative sign, also `-0`, makes the output not valid (ADR-0241 (a)).
- The decoder of the check keeps the sign of the integer token `-0` (ADR-0241 (b)).
- A login rate that is not finite makes the output not valid (ADR-0241 (c)).
- The check tests the validity before each bound rule and before it builds the report (ADR-0241 (d)).
- ADR-0241 amends ADR-0240 (k) and its Risks.
- The scenario "Slow request in the flood" gets the precondition of a valid output of `oha`.
- `CHANGELOG.md` gets an entry under `[Unreleased]`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: "Load test in CI" requires a valid output of `oha` in the scenario of the slow request. It adds two scenarios for an output that is not valid.

## Out of scope

- A change of the server, of a setting, of `deploy/ci/load.sh`, or of the steps of `.github/workflows/ci.yml`.
- A sign rule for a field of the schema type `number`, for example `rps.min`.
- A status count above the range of a float. It still fails with the generic message (ADR-0241, Consequences).
- A change of the fixture `OHA_JSON`. `deploy/ci/test_load_sh.py` reads it.

## Impact

- Code: `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. No crate changes.
- Docs: ADR-0241, the Status of ADR-0240, `docs/adr/README.md`, and `CHANGELOG.md`. `reliability.md` §6 does not state the validity rules and stays.
