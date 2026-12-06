"""Build flood test cases and probe the flood check."""

import contextlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile
from unittest.mock import patch

# Model the default JSON output of oha v1.16.0, without success breakdown.
# https://github.com/hatoo/oha/blob/v1.16.0/src/printer.rs
# Summary, histogram, percentile, and detail times use seconds.
# Only metrics.latency_ms uses milliseconds.
OHA_JSON = r'''{
  "summary": {"successRate": 1.0, "total": 4.0, "slowest": 3.0,
    "fastest": 0.5, "average": 2.0, "requestsPerSec": 50.0,
    "totalData": 20000, "sizePerRequest": 100, "sizePerSec": 5000.0},
  "metrics": {"success_rate": 1.0, "requests_per_sec": 50.0,
    "latency_ms": {"min": 500.0, "mean": 2000.0, "p50": 2000.0,
      "p95": 2500.0, "p99": 2750.0, "max": 3000.0}},
  "responseTimeHistogram": {"0.5": 10, "2": 90, "3": 100},
  "latencyPercentiles": {"p10": 0.5, "p25": 1.0, "p50": 2.0,
    "p75": 2.25, "p90": 2.4, "p95": 2.5, "p99": 2.75,
    "p99.9": 3.0, "p99.99": 3.0},
  "firstByteHistogram": {"0.25": 10, "1": 90, "2": 100},
  "firstBytePercentiles": {"p10": 0.25, "p25": 0.5, "p50": 1.0,
    "p75": 1.25, "p90": 1.4, "p95": 1.5, "p99": 1.75,
    "p99.9": 2.0, "p99.99": 2.0},
  "rps": {"mean": 50.0, "stddev": null, "max": 80.0, "min": 20.0,
    "percentiles": {"p10": 20.0, "p25": 30.0, "p50": 50.0,
      "p75": 60.0, "p90": 70.0, "p95": 75.0, "p99": 80.0,
      "p99.9": 80.0, "p99.99": 80.0}},
  "details": {"DNSDialup": {"average": 0.02, "fastest": 0.01, "slowest": 0.03},
    "DNSLookup": {"average": 0.002, "fastest": 0.001, "slowest": 0.003},
    "firstByte": {"average": 1.0, "fastest": 0.25, "slowest": 2.0}},
  "statusCodeDistribution": {"401": 80, "429": 20, "503": 100},
  "errorDistribution": {}
}'''

BUDGET_NOTICE = "budget filled before the permit timeout"
UNREAD_LOG = "the flood check could not read the app log of the flood window"
NEGATIVE_TIME = "oha schema: times must be nonnegative"
NONFINITE_RATE = "oha schema: the login rate must be finite"
NONNEGATIVE_INTEGER = "oha schema: expected a nonnegative integer"
DUPLICATE_FIELD = "oha schema: duplicate field names"
WRONG_ANSWER_COUNT = "flood must have exactly 200 answers"
SLOW_REQUEST = "slowest request exceeds 5 s"
CAUSE_MISMATCH = "password hash permit count differs from 503 count"
HISTOGRAMS = ("responseTimeHistogram", "firstByteHistogram")
SIGNED_ZERO_TOKENS = ("-0", "-0.0", "-0e0")


def fixture(section=None, **changes):
    document = json.loads(OHA_JSON)
    if section:
        document[section].update(changes)
    return document


def budget_fixture(slowest=3.0):
    document = fixture("summary", slowest=slowest)
    document["statusCodeDistribution"] = {"401": 101, "429": 99, "503": 0}
    return document


def bound_failure_cases():
    statuses = "statusCodeDistribution"
    slow = fixture(statuses, **{"401": 100, "429": 97, "503": 3})
    slow["summary"]["slowest"] = 6.0
    return {
        "B1": (fixture(statuses, **{"401": 104, "429": 0, "503": 96}), 96, 0,
               "flood 401 count 104 exceeds the upper bound 103"),
        "B2": (fixture(statuses, **{"401": 99, "429": 101, "503": 0}), 0, 0,
               "flood has no 503 answer and its 401 count 99 is below the range 100 to 103"),
        "B3": (fixture(), None, 0, UNREAD_LOG),
        "B4": (fixture(), 100, 7, "oha exited with status 7"),
        "B5": (fixture(statuses, **{"503": 99}), 99, 0,
               WRONG_ANSWER_COUNT),
        "B6": (fixture("errorDistribution", **{"connection closed": 1}), 100, 0,
               "oha reported errors"),
        "B7": (fixture(statuses, **{"503": 99, "500": 1}), 99, 0,
               "unexpected HTTP status: 500"),
        "B8": (fixture(), 99, 0, CAUSE_MISMATCH),
        "B9": (slow, 3, 0, SLOW_REQUEST),
    }


def bound_rule_ran(*args):
    raise AssertionError("bound rule ran")


class BoundProbe:
    __eq__ = __ne__ = __lt__ = __le__ = __gt__ = __ge__ = bound_rule_ran
    __add__ = __radd__ = __sub__ = __rsub__ = __mul__ = __rmul__ = bound_rule_ran
    __truediv__ = __rtruediv__ = __bool__ = bound_rule_ran


class StatusProbe(str):
    __eq__ = __ne__ = bound_rule_ran
    __hash__ = str.__hash__


@contextlib.contextmanager
def bound_rule_probes(flood, document):
    probe = BoundProbe()
    document["statusCodeDistribution"][StatusProbe("500")] = 1
    with patch.multiple(flood, IP_BUDGET=probe, PERMITS=probe,
                        REQUESTS=probe, MAX_SECONDS=probe):
        yield probe


def time_field_paths(document):
    for key in ("total", "slowest", "fastest", "average"):
        yield "summary", key
    for section in ("latencyPercentiles", "firstBytePercentiles"):
        for key in document[section]:
            yield section, key
    for key in document["metrics"]["latency_ms"]:
        yield "metrics", "latency_ms", key
    for detail in ("DNSDialup", "DNSLookup", "firstByte"):
        for key in ("average", "fastest", "slowest"):
            yield "details", detail, key


def set_time_field(document, path, value):
    target = document
    for key in path[:-1]:
        target = target[key]
    target[path[-1]] = value


def replace_first_boundary(document, section, boundary):
    histogram = document[section]
    first = next(iter(histogram))
    document[section] = {
        boundary if key == first else key: count for key, count in histogram.items()
    }


def permit_app_log(count=100):
    line = json.dumps({
        "timestamp": "2026-11-05T13:50:01.123Z", "level": "ERROR",
        "fields": {"message": "request failed", "error_code": "E-WEB-009",
                   "request_id": "0b6c...",
                   "chain": "The request took too long and was stopped. Try again.",
                   "stage": "password hash permit"},
        "target": "recipe_web::error::log",
        "span": {"route": "/login", "name": "request"},
    })
    return (line + "\n") * count


def run_check_cli(script, document, app_log, *flags):
    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        source, logs, report, summary = [root / name for name in ("oha.json", "app.log", "report.json", "summary")]
        text = document if isinstance(document, str) else json.dumps(document)
        source.write_text(text, encoding="utf-8", newline="\n")
        if isinstance(app_log, str):
            logs.write_text(app_log, encoding="ascii")
        elif app_log is not None:
            logs.write_bytes(app_log)
        summary.touch()
        result = subprocess.run(
            [sys.executable, "-I", "-B", script, "check", str(source),
             str(logs), "--output", str(report), *flags],
            env={**os.environ, "GITHUB_STEP_SUMMARY": str(summary)},
            capture_output=True, text=True, check=False,
        )
        report_text = report.read_text(encoding="utf-8") if report.exists() else None
        return result, report_text, summary.read_text(encoding="utf-8")


def assert_published_report(test, document, count, report, failures):
    result, report_text, _ = test.run_check_cli(document, permit_app_log(count))
    test.assertEqual(result.returncode, int(bool(failures)), result.stderr)
    test.assertEqual(result.stderr, ". ".join(failures) + "\n" if failures else "")
    test.assertIsNotNone(report_text)
    test.assertEqual(result.stdout, report_text)
    published = json.loads(report_text)
    test.assertEqual(published["failures"], failures)
    test.assertEqual(published, report)
