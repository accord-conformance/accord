#!/usr/bin/env python3
"""Compares an Accord result file with run-tests.php results (SPEC §7, M1 validation).

    php run-tests.php -W run-tests.txt …
    accord run … -o results.json
    python3 tools/compare_run_tests.py run-tests.txt results.json
"""
import json
import re
import sys
from collections import Counter

# Accord statuses that mean the same as each run-tests.php result.
SAME = {
    "PASSED": {"pass"},
    "FAILED": {"fail", "crash", "timeout"},
    "SKIPPED": {"skip", "missing-capability"},
    "XFAILED": {"xfail"},
    "WARNED": {"xpass"},
    "BORKED": {"harness-error"},
}


def main(run_tests, results):
    with open(results) as f:
        accord = {r["test"]: r for r in json.load(f)["results"]}
    reference = {}
    with open(run_tests) as f:
        for line in f:
            result, path = line.rstrip("\n").split("\t")
            reference["php-src:" + re.search(r"/((?:Zend|ext|sapi|tests)/.*)", path)[1]] = result
    both = accord.keys() & reference.keys()
    # Not runnable by Accord yet: sections that it does not implement.
    runnable = {t for t in both if accord[t]["status"] != "unsupported"}
    different = sorted(t for t in runnable if accord[t]["status"] not in SAME[reference[t]])
    for test in different:
        note = (accord[test].get("diff") or "").replace("\n", "\n    ")
        print(f"{test}\n    run-tests.php: {reference[test]}, accord: {accord[test]['status']}\n    {note}")
    same = len(runnable) - len(different)
    print(f"{same} of {len(runnable)} runnable tests are the same ({100 * same / len(runnable):.2f}%)")
    print(f"{len(both) - len(runnable)} unsupported, {len(accord.keys() ^ reference.keys())} in only one file")
    print(dict(Counter(r["status"] for r in accord.values())))
    # The M1 criterion (SPEC §10).
    return 0 if runnable and same / len(runnable) >= 0.995 else 1


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
