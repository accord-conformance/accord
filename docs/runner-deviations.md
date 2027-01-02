# Differences from run-tests.php

The runner follows `run-tests.php` from **php-8.6.1**
(commit `0d720c4cbf659b2b50c996c7d0557752ff376815`). If that file changes in a newer
php-src release, `accord run` warns and uses 8.6.1 until the runner is updated (SPEC §7).

## Validation (SPEC §7, M1)

Both runners ran the same program, as a normal user on Linux x86-64, on 2026-12-28.

| Engine | Tests | Runnable | Same status |
|---|---|--:|--:|
| Zend 8.6.1 | `Zend/tests` and `ext/standard/tests` (the criterion) | 9,812 | 9,812 (100%) |
| Zend 8.6.1 | all of php-src | 23,698 | 23,698 (100%) |
| Zend 8.3.6 | `Zend/tests` and most of `ext/standard/tests` | 8,968 | 8,968 (100%) |

- Zend 8.6.1 passes nearly every test, so its rows say little about failures. Zend 8.3.6 is
  too old for these tests and fails 1,953 of them, which shows that Accord reports a failure where
  `run-tests.php` does. That run leaves out some `ext/standard/tests` directories, such as
  `http` and `streams`, where many tests wait for a timeout.
- One php-src test fails with both runners: `ext/pdo_pgsql/tests/transations_deprecations.phpt` needs
  the `pdo_pgsql` extension but does not say so.
- In that run, 53 tests in the two directories, and 384 in all, were `unsupported`, because they need the
  CGI program or phpdbg. The engine was built without both, so `run-tests.php` skipped them. Accord runs
  them since 2026-12-30.

The `Reference` workflow repeats the first comparison. `tools/compare_run_tests.py` compares two runs.

## What the statuses mean

| `run-tests.php` | Accord |
|---|---|
| PASS, also after one retry | `pass` |
| FAIL | `fail`; `crash` if a signal ended the program; `timeout` if it was stopped |
| SKIP | `skip`; `missing-capability` if the engine has no such extension or program |
| XFAIL | `xfail` |
| WARN, because an XFAIL test passes | `xpass` |
| BORK | `harness-error`, with the reason in `diff` |

## Deliberate differences

No test in the validation has a different status because of these.

- **Directory.** Each test runs in a new temporary directory with copies of the support files.
  `run-tests.php` runs in the php-src directory, where a test can see files that earlier tests left.
  The other `.phpt` files are there only for a test that mentions `phpt`.
- **Environment.** Tests get a small fixed environment with `TZ=UTC` and `LC_ALL=C`, not the
  caller's. `HOME`, `TMPDIR` and `TEMP` are a new directory for each test.
- **Timeout.** 60 seconds for the whole test. `run-tests.php` allows 60 seconds without output.
- **Output limit.** A test that writes over 64 MiB is stopped and reported as `timeout`.
- **Memory.** Each process of a test can allocate 3 GiB (`ulimit -d`). Some tests ask for as much as they
  can get, and an engine without a working `memory_limit` would use up the machine's memory. A test whose
  SKIPIF asks for `RUN_RESOURCE_HEAVY_TESTS` or reads `/proc/meminfo` runs alone, and can allocate all
  free memory except 1 GiB.
- **REDIRECTTEST.** `run-tests.php` reports each test of the other directory, and nothing for the test
  that redirects. Here a test ID has one result, so the redirecting test fails if one of the others
  fails, and its `diff` names them.
- **Not run.** `ext/pdo_firebird/tests/dialect_1.phpt` needs a database with the old SQL dialect. php-src's own
  jobs have none, and neither has `services/`, so both skip it. With such a database, PHP 8.6.1 fails it: it
  prints `2` where the test expects `2.000000`.
- **Compressed requests.** GZIP_POST and DEFLATE_POST send valid data that is not made smaller, because
  Accord has no compression library.
- **Servers.** With `--test-env services/env.toml`, tests get the variables in that file. It also
  puts files next to some tests that look there for a running server.
- **Retry.** A test that SIGTERM ended and that failed runs once more. On an engine that does not check process
  IDs, `ext/posix/tests/posix_kill_pidoverflow.phpt` sends that signal to every process it can reach,
  including tests that run at the same time.
- **Extensions.** A shared extension is loaded only for an engine whose `engine.toml` has `extension_dir`.
- **Streams.** A stream that CAPTURE_STDIO leaves out is connected to `/dev/null`, not to the terminal.
- **SKIPIF.** Runs for every test. `run-tests.php` reuses the result of equal code in the same directory.
- **Patterns.** Rust's `regex` has no lookaround or backreferences. A test that uses them in
  EXPECTREGEX or `%r…%r` would be a `harness-error`. The exception is `((?!text).)*$`, which one test uses.
- **Diffs.** `{ROOT}` and `{TMP}` stand for the temporary directories, so that results do not differ
  from run to run.
