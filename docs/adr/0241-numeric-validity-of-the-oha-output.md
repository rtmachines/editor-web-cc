# ADR-0241: Numeric validity of the oha output

Status: Proposed. Amends ADR-0240 (k) and its Risks (a negative time, a rate that is not finite, or a duplicate member makes the output invalid).
Date: 2026-12-06
Deciders: project owner

## Context

ADR-0240 (k) defines a valid output of `oha`. Only a valid output gets a report of the flood check. `deploy/ci/load_flood.py` applies the definition. These facts shape the decision:

- The check tests `value < 0` on each time of `time_fields`. Python gives `False` for `-0.0 < 0`.
- `json.loads` gives `-0.0` for the JSON number `-1e-400`. This applies to `metrics.latency_ms` and to the percentiles.
- `time_fields` reads a histogram key with `float`. `float` gives `-0.0` for the histogram key `"-1e-400"`.
- Thus a negative time below the smallest float passes.
- The conversion `/ 1000` of `metrics.latency_ms` gives `-0.0` for `-1e-321`. The check then publishes a passed report.
- `json.loads` gives the integer `0` for the integer token `-0`. The sign of the token is lost before any rule runs.
- `json.loads` keeps the last value of a duplicate member name. A token in an earlier occurrence then gets no rule.
- The login rate of ADR-0128 (x) divides by the total time. A total time of `1e-307` passes the schema. With 100 completed logins, the rate is then infinite.
- The JSON report with an infinite rate cannot be written.
- `publish` writes the report with `allow_nan=False`. The process then fails with the generic message "CI flood input could not be read."
- ADR-0240 (Risks) names the defects of the sign and of the rate and gives them to a later change. `oha` does not write such an output.

## Decision drivers

- A rule of ADR-0240 (k) holds for each occurrence of a member in each JSON text that `json.loads` accepts (R30). The Negative consequences name the exceptions: an integer that `float` cannot convert raises `OverflowError`.
- An output that is not valid never gets a report, also when a bound rule fails (R31).
- A valid time of 0 and a histogram boundary of 0 still pass.
- No new number. The check takes its bounds from `reliability.md` §7.11 (ADR-0240 drivers).
- No change of the server, of `load.sh`, or of the steps of `ci.yml`.

## Considered options

- Option 1: test the sign of each time, keep the sign of the token `-0`, and require a finite login rate. Pros: one rule for each defect, and a time of 0 passes. Cons: the decoder gets a hook for the token `-0` and a hook for a duplicate member name.
- Option 2: a smallest total time, for example 1 ms. Cons: a new number that is not in `reliability.md` §7.11. It does not close the defects of the sign.
- Option 3: reject each time that is not above 0. Cons: a valid time of 0 and a histogram boundary of 0 then fail.
- Option 4: read each number as `decimal.Decimal`. Pros: the text keeps its sign. Cons: the schema and every rule then need a second numeric type.

## Decision

This ADR proposes **Option 1**. The owner accepts or refuses it with the plan of the change `oha-output-numeric-check`.

- (a) Sign. A time with a negative sign is negative, also `-0`. The check tests `math.copysign(1.0, value) < 0` on each value of `time_fields`.
  - This rule covers the decoded values, the histogram keys, and the times in seconds after the conversion `/ 1000`.
  - A time of `0` or `0.0` has a positive sign and passes.
- (b) Decoder. The decoder of the check reads the integer token `-0` as the float `-0.0`. Each other integer token stays an integer with its exact value.
  - Thus rule (a) rejects the token `-0` in a time.
  - A signed zero (`-0`, `-0.0`, or `-0e0`) in a field of the schema type `integer` fails the schema rule "expected a nonnegative integer".
  - These fields are the status counts, the integer fields of `summary`, the error counts, and the histogram counts.
  - The same tokens pass in a field of the schema type `number` or `nullable`, for example `rps.min` and `rps.stddev`.
  - The rule covers each occurrence of a member. The decoder rejects an object with a duplicate member name before any rule of the check runs.
- (c) Login rate. The check computes the login rate of ADR-0128 (x) before it builds the report. A rate that is not finite makes the output invalid.
- (d) Validity. This item replaces the definition of ADR-0240 (k).
  - The output of `oha` is valid when all five conditions below hold.
    1. The decoder of (b) accepts it.
    2. It passes the schema.
    3. It has a total time above 0.
    4. It has no time with a negative sign by (a) and (b).
    5. It has a finite login rate by (c).
  - The check tests the validity before each bound rule of ADR-0240 (a) to (d) and ADR-0128 (w). It tests it also before it builds the report.
  - The other rules of ADR-0240 (k) stay. An output that is not valid gets no report. The step that requires the values then fails the job of either leg.
- (e) Messages. Rule (a) keeps the message "oha schema: times must be nonnegative". Rule (c) gives the message "oha schema: the login rate must be finite".
  - The duplicate rule of (b) gives the message "oha schema: duplicate field names". No message echoes a value of the input.
- (f) Amendment of ADR-0240 (Risks). The risk "item (k) does not reject a login rate that is not finite or a time of negative zero" no longer applies.
- (g) Scope. Only `deploy/ci/load_flood.py` parses the output of `oha`. `deploy/ci/load.sh` gives the file to the check and reads no value of it.

## Consequences

### Positive

- No output that is not valid gets a report, also with a bound failure.
- The report and the `Flood:` line never show `-0.0` or an infinite rate.
- A login rate that is not finite gives the message of (e) and not "CI flood input could not be read."

### Negative

- The check holds one more rule and two decoder hooks.
- A signed zero in a field of the schema type `integer` fails the check. Before, the check read the token `-0` as 0. `oha` does not write a signed zero in such a field.
- `float` rounds an integer to the nearest float. An integer that `float` cannot convert raises `OverflowError`. The check then fails with the generic message and writes no report, as before.
- Two places convert an integer to a float:
  - `finite` converts each integer in a field of the schema type `time`, `number`, or `nullable`.
  - The rate division of (c) converts the sum of the `401` and `429` counts when the total time is a float.
- An integer total time passes the schema only when `float` can convert it. With such a total time, the division raises `OverflowError` only for a quotient above the range of a float.
- With an integer total time that passes the schema and a quotient in the range of a float, the rate is finite. A `401` or `429` count that `float` cannot convert then gives a report with the count failure.
- The `503` count does not go into the rate. A `503` count that `float` cannot convert still gives a report with the count failure.

### Risks and mitigations

- Risk: a later edit moves a validity rule after a bound rule or after the report. Mitigation: the rows S5, S6, S7, S8, R2, R3, and R7 of the case matrix in `tasks.md` of the change `oha-output-numeric-check` fail on such an edit.
- Risk: a later edit rejects a valid time of 0 or a signed zero in a field of the schema type `number` or `nullable`. Mitigation: the rows G2, R4, and T4 of the same case matrix expect a passed check.

## Related

- ADR-0240 (k) (valid output of `oha`), (Risks)
- ADR-0128 (w) (fail rules of the flood), (x) (login rate)
- `reliability.md` §6 (Load row), §7.11
- `overview.md` §7: R30, R31
- Change `openspec/changes/oha-output-numeric-check`
