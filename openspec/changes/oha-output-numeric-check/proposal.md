# Proposal: numeric validity of the oha output

## Why

The flood check of the job `load` accepts some outputs of `oha` with a negative time or an infinite rate (R30, R31).

- A time with a negative sign below the smallest float becomes `-0.0`. The check tests `value < 0` and accepts it. A passed report can then show `"p99_seconds": -0.0`.
- `json.loads` reads the integer token `-0` as `0`. The sign is lost before any rule runs.
- A total time of `1e-307` with 100 completed logins gives an infinite login rate. The check then cannot write its JSON report.
- `json.loads` keeps the last value of a duplicate member name. A token in an earlier occurrence then gets no rule.

ADR-0240 (Risks) gives these defects to a later change. `oha` does not write such an output, so the severity is low.

## What Changes

- A time with a negative sign, also `-0`, makes the output not valid (ADR-0241 (a)).
- The decoder of the check keeps the sign of the integer token `-0` (ADR-0241 (b)).
- The decoder rejects an object with a duplicate member name (ADR-0241 (b)).
- A login rate that is not finite makes the output not valid (ADR-0241 (c)).
- The check tests the validity before each bound rule and before it builds the report (ADR-0241 (d)).
- ADR-0241 amends ADR-0240 (k) and its Risks.
- Each scenario that promises a bound message or a pass gets the precondition of a valid output of `oha` (ADR-0241 (d)).
- A failed check fails only the job of the leg `musl` when it writes a report. A failed check without a report fails the job of either leg.
- `CHANGELOG.md` gets an entry under `[Unreleased]`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the new requirement "Numeric validity of the flood result" holds three scenarios for an output that is not valid.
- `operations`: the scenarios of "Load test in CI" for a slow request and for 199 answers require a valid output.
- `operations`: "Pass rule of the login flood" and "Cause of each 503 answer of the flood" change their rule for a failed check. After a failed check with a report, only the job of the leg `musl` fails.
- `operations`: "Cause of each 503 answer of the flood" adds two scenarios with a slow request. One has a matching cause, and one has a cause mismatch.
- `operations`: the scenario "Budget filled before the permit timeout" requires exactly 200 answers.
- `operations`: three requirements add the precondition of a valid output to each scenario of a bound message or a pass.
  - They are "Pass rule of the login flood", "Report and notice of the login flood", and "Cause of each 503 answer of the flood".

## Out of scope

- A change of the server, of a setting, of `deploy/ci/load.sh`, or of the steps of `.github/workflows/ci.yml`.
- A sign rule for a field of the schema type `number` or `nullable`, for example `rps.min` or `rps.stddev`.
- An integer that `float` cannot convert in `finite` or in the rate division. That conversion raises `OverflowError`, and the check fails with the generic message and writes no report (ADR-0241, Negative consequences). The check does not convert other fields, for example `summary.totalData`.
- A change of the fixture `OHA_JSON`. `deploy/ci/test_load_sh.py` reads it.

## Impact

- Code: `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. No crate changes.
- Docs: ADR-0241, the Status of ADR-0240, `docs/adr/README.md`, and `CHANGELOG.md`. `reliability.md` §6 does not state the validity rules and stays.
