# ADR-0241: Numeric validity of the oha output

Status: Proposed. Amends ADR-0240 (k) and its Risks (a negative time, also `-0`, or a rate that is not finite makes the output invalid).
Date: 2026-12-06
Deciders: project owner

## Context

ADR-0240 (k) defines a valid output of `oha`. Only a valid output gets a report of the flood check. `deploy/ci/load_flood.py` applies the definition. These facts shape the decision:

- The check tests `value < 0` on each time of `time_fields`. Python gives `False` for `-0.0 < 0`.
- `json.loads` gives `-0.0` for the JSON text `-1e-400`. Thus a negative time below the smallest float passes. This applies to `metrics.latency_ms`, to the percentiles, and to a histogram key.
- The conversion `/ 1000` of `metrics.latency_ms` gives `-0.0` for `-1e-321`. The check then publishes a passed report.
- `json.loads` gives the integer `0` for the integer token `-0`. The sign of the token is lost before any rule runs.
- The login rate of ADR-0128 (x) divides by the total time. A total time of `1e-307` passes the schema and gives an infinite rate. The JSON report then cannot be written.
- `publish` writes the report with `allow_nan=False`. The process then fails with the generic message "CI flood input could not be read."
- ADR-0240 (Risks) names these defects and gives them to a later change. `oha` does not write such an output.

## Decision drivers

- A rule of ADR-0240 (k) holds for each JSON text that `json.loads` accepts (R30).
- An output that is not valid never gets a report, also when a bound rule fails (R31).
- A valid time of 0 and a histogram boundary of 0 still pass.
- No new number. The check takes its bounds from `reliability.md` §7.11 (ADR-0240 drivers).
- No change of the server, of `load.sh`, or of the steps of `ci.yml`.

## Considered options

- Option 1: test the sign of each time, keep the sign of the token `-0`, and require a finite login rate. Pros: one rule for each defect, and a time of 0 passes. Cons: the decoder gets a hook for the token `-0`.
- Option 2: a smallest total time, for example 1 ms. Cons: a new number that is not in `reliability.md` §7.11. It does not close the defects of the sign.
- Option 3: reject each time that is not above 0. Cons: a valid time of 0 and a histogram boundary of 0 then fail.
- Option 4: read each number as `decimal.Decimal`. Pros: the text keeps its sign. Cons: the schema and every rule then need a second numeric type.

## Decision

This ADR proposes **Option 1**. The owner accepts or refuses it with the plan of the change `oha-output-numeric-check`.

- (a) Sign. A time with a negative sign is negative, also `-0`. The check tests `math.copysign(1.0, value) < 0` on each value of `time_fields`.
  - This rule covers the decoded values, the histogram keys, and the times in seconds after the conversion `/ 1000`.
  - A time of `0` or `0.0` has a positive sign and passes.
- (b) Token `-0`. The decoder of the check reads the integer token `-0` as the float `-0.0`. Each other integer token stays an integer.
  - Thus rule (a) rejects the token `-0` in a time.
  - In a field of the schema type `integer`, the token `-0` fails the schema rule "expected a nonnegative integer".
- (c) Login rate. The check computes the login rate of ADR-0128 (x) before it builds the report. A rate that is not finite makes the output invalid.
- (d) Validity. This item replaces the definition of ADR-0240 (k).
  - The output of `oha` is valid when it passes the schema and has a total time above 0. It also has no time with a negative sign by (a) and (b), and a finite login rate by (c).
  - The check tests the validity before each bound rule of ADR-0240 (a) to (d) and ADR-0128 (w). It tests it also before it builds the report.
  - The other rules of ADR-0240 (k) stay. An output that is not valid gets no report. The step that requires the values then fails the job of either leg.
- (e) Messages. Rule (a) keeps the message "oha schema: times must be nonnegative". Rule (c) gives the message "oha schema: the login rate must be finite". No message echoes a value of the input.
- (f) Amendment of ADR-0240 (Risks). The risk "item (k) does not reject a login rate that is not finite or a time of negative zero" no longer applies.
- (g) Scope. Only `deploy/ci/load_flood.py` parses the output of `oha`. `deploy/ci/load.sh` gives the file to the check and reads no value of it.

## Consequences

### Positive

- No output that is not valid gets a report, also with a bound failure.
- The report and the `Flood:` line never show `-0.0` or an infinite rate.
- A login rate that is not finite gives the message of (e) and not "CI flood input could not be read."

### Negative

- The check holds one more rule and one decoder hook.
- The token `-0` in a count of the schema now fails the check. Before, the check read it as 0. `oha` does not write this token.
- A status count above the range of a float still stops the rate with `OverflowError`. The check then fails with the generic message and writes no report, as before.

### Risks and mitigations

- Risk: a later edit moves a validity rule after a bound rule. Mitigation: each numeric test runs once with `summary.slowest` of 3 s and once with 6 s. Each run expects no report.
- Risk: a later edit rejects a valid time of 0. Mitigation: a test with a time of 0 and a histogram boundary of 0 expects a passed check.

## Related

- ADR-0240 (k) (valid output of `oha`), (Risks)
- ADR-0128 (w) (fail rules of the flood), (x) (login rate)
- `reliability.md` §6 (Load row), §7.11
- `overview.md` §7: R30, R31
- Change `openspec/changes/oha-output-numeric-check`
