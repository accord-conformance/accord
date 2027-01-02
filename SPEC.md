# Accord — neutral conformance harness for PHP engines

> Working name. Keep the final name neutral and without "PHP".

## 1. Purpose

Accord runs one test corpus against many PHP engine implementations
(Zend/php-src, php-rust, zphp, phprs, …) as black boxes and publishes
comparable, reproducible results.

Goals:
- One runner, one corpus, many engines. No engine is privileged in tooling.
- Zend is the reference implementation, not an absolute oracle.
- Every result is reproducible from the refs it records (harness commit,
  engine digest, php-src tag and commit).
- Every result shows how current an engine keeps with php-src: runs use the
  latest php-src release at submission time, not a fixed pin.
- Each engine project maintains its own adapter and expectations.

Non-goals:
- Not a PHP implementation. Never links, embeds or FFI-calls any engine.
- Not a performance benchmark (possible separate track later).
- Does not rank engines. It publishes data.

## 2. Governance

GitHub organization (placeholder handle: `accord-conformance`).

Teams:
- `owners` — at least 2 people, ideally from different engine projects.
- `core` — harness code: runner, formats, CI, dashboard.
- `classification` — reviews verdict changes; must include members
  affiliated with at least 2 different engines.
- `engine-<name>` — one per engine; owns `engines/<name>/`.

Rules:
- `main` is protected: PR + green CI required, no direct pushes (owners included).
- CODEOWNERS maps paths to teams (see §4).
- A classification change needs approvals from 2 reviewers affiliated with
  different engines. Enforced by a CI check reading `governance/affiliations.toml`.
  Interim: until `classification` has members affiliated with at least 2 different
  engines, one owner decides, and merging the pull request is the approval. Once it
  has them, anyone may ask to review such an entry again under the full rule.
- A reviewer may not approve reclassifying a test that their own engine
  currently fails. CI-enforced.
- Format/schema changes go through an RFC in `rfcs/`, open ≥ 7 days,
  lazy consensus; owners break ties.
- Only open-source engines are accepted: source must be public under an
  OSI-approved license and the adapter must build reproducibly. Closed-source
  engines are not accepted.
- Code of Conduct: Contributor Covenant.

## 3. Core concepts

- **Engine** — a PHP implementation run as an opaque executable via an adapter.
- **Reference engine** — Zend from php-src at the run's corpus tag. It produces expected
  outputs for differential tests and is run and scored like every other engine.
- **Corpus** — test sources: `php-src` (the latest php-src release tag at
  submission time, resolved per run and recorded in the result), `community`
  (owned by Accord), later `ecosystem` suites.
- **Submission** — one run of one engine whose results JSON is sent to the
  results repository (§9).
- **Corpus lag** — how far the php-src tag of an engine's latest submission is
  behind the newest php-src release, in releases and days. Shown on the dashboard.
- **Test ID** — `<source>:<path>`, e.g.
  `php-src:Zend/tests/closures/closure_001.phpt`,
  `community:filter/validate_email_rejects_garbage.phpt`.

### Verdicts (the reference is not absolute)

| Verdict | Meaning | Scored |
|---|---|---|
| `normative` | Language / stdlib behavior | yes |
| `zend-artifact` | Outcome depends on Zend internals: leak checks (`--XLEAK--`), OPcache/JIT, exact `memory_get_usage()`, GC counters, refcount output, opcode dumps, `zend_test` extension | no (run and shown) |
| `implementation-defined` | Left open in practice: recursion limits, resource IDs, `spl_object_id()` values, wording of some warnings | no (shown) |
| `disputed` | Reference behavior believed to be a Zend bug; must link a php-src issue. A divergence passes only if declared in `divergences.toml` | yes |
| `unclassified` | Default; scored as normative, counted separately | yes |

Heuristic candidates: `accord classify --candidates` proposes `zend-artifact`
for tests matching `--XLEAK--`, `opcache.` in `--INI--`, `zend_test` in
`--EXTENSIONS--`, `memory_get_usage`, `gc_status`, `debug_zval_dump`,
`ZEND_DEBUG`. Candidates are suggestions only. Nothing is excluded without a
reviewed classification entry.

## 4. Repository layout

```
accord/
  Cargo.toml                # workspace
  crates/
    accord-core/            # IDs, verdicts, statuses, schema validation
    accord-phpt/            # .phpt parser + EXPECTF matcher + normalization
    accord-runner/          # execution via adapters, isolation, timeouts
    accord-report/          # results JSON -> static HTML matrix
    accord-cli/             # `accord` binary
  corpus/
    php-src/                # checkout of the resolved tag, not committed, never edited
    community/              # tests owned by Accord (CC0-1.0)
  classification/           # verdict entries (*.toml)
  engines/
    zend/      engine.toml expected.toml divergences.toml
    php-rust/  ...
    zphp/      ...
  schemas/                  # JSON Schemas for every TOML/JSON format
  governance/affiliations.toml
  rfcs/
  action/                   # reusable GitHub Action
  services/                 # servers that tests need, and how to reach them
  docs/
  .github/CODEOWNERS
```

```
/crates/            @accord-conformance/core
/schemas/           @accord-conformance/core
/services/          @accord-conformance/core
/classification/    @accord-conformance/classification
/corpus/community/  @accord-conformance/classification
/engines/zend/      @accord-conformance/core
/engines/php-rust/  @accord-conformance/engine-php-rust
/engines/zphp/      @accord-conformance/engine-zphp
```

Results live in a separate repository, `accord-conformance/results` (§9).

## 5. Engine onboarding

Participation levels:
1. **Listed** — `core` writes an adapter from public releases.
2. **Self-maintained** — the engine team owns `engines/<name>/`.
3. **Contributor** — adds tests to `community/`.
4. **Reviewer** — joins `classification`.

Steps:
1. PR adding `engines/<name>/engine.toml` plus empty `expected.toml` and `divergences.toml`.
2. CI builds or pulls the engine, runs the probe (version, SAPIs, extensions), then a full run.
3. The engine team generates expectations: `accord expect --from results.json`.
4. Merge; the team becomes `engine-<name>`.
5. Optional: add the Accord Action to the engine's own CI.

Gate (Accord CI and the Action):
- a failing test not listed in `expected.toml` → red;
- a listed test that now passes → "stale expectation" warning (red with `--strict`).

## 6. Data formats

Every format has a JSON Schema in `schemas/`, validated in CI.

`engine.toml`
```toml
name = "php-rust"
homepage = "https://github.com/francescotinti/php-rust"
php_version = "8.5"   # declared target, informational; the corpus is always the latest php-src

[source]
image = "ghcr.io/example/phpr@sha256:..."   # preferred: pinned digest
# build = { repo = "...", rev = "<commit>", script = "build.sh" }
#         rev = "corpus" is the run's php-src commit, for the reference engine only

[run]
binary = "phpr"
args = []           # prepended to every invocation
ini_flag = "-d"     # how --INI-- entries are passed
sapis = ["cli"]     # cli | cli-server | cgi
# cgi = "phpr-cgi"      # answers web requests like php-cgi; next to `binary`
# phpdbg = "phpr-dbg"   # next to `binary`

[probe]
extensions = "phpr -m"       # split at spaces, without a shell
# version = "phpr --version"   # default: "phpr -v"
# extension_dir = "..."        # prints the directory of extensions that tests can load
```

`expected.toml`
```toml
[[fail]]
test = "php-src:Zend/tests/gc_045.phpt"
reason = "cycle collector timing differs"
issue = "https://github.com/..."   # optional
```

`divergences.toml`
```toml
[[divergence]]
test = "php-src:ext/standard/tests/foo.phpt"
kind = "disputed"   # must equal the test's verdict: disputed | implementation-defined
rationale = "..."
```

`classification/*.toml`
```toml
[[entry]]
match = "php-src:Zend/tests/gc_*.phpt"   # exact ID or glob
verdict = "zend-artifact"
rationale = "asserts exact gc_status() counters"
refs = ["https://github.com/php/php-src/blob/<tag>/Zend/zend_gc.c"]
```
Exact ID beats glob. Conflicting entries are a CI error.

`services/env.toml` — how tests reach the servers they need, the same for every engine
```toml
[env]
MYSQL_TEST_USER = "root"

[[tests]]                                 # only for matching tests
match = "php-src:ext/pdo/tests/*.phpt"    # exact ID or glob
env = { PDOTEST_DSN = "sqlite::memory:" }
files = ["server.pid"]                    # optional: empty files next to the test, which look
                                          # like those of a running server
```

Result JSON (one file per engine per run):
```json
{
  "harness": {"version": "0.1.0", "commit": "..."},
  "engine": {"name": "php-rust", "version": "...", "digest": "sha256:..."},
  "corpus": {"php-src": {"tag": "php-8.5.7", "commit": "...",
             "resolved_at": "2026-12-07T00:00:00Z"},
             "community": "<commit>"},
  "started_at": "2026-12-07T00:00:00Z",
  "results": [
    {"test": "php-src:Zend/tests/add_001.phpt", "status": "pass",
     "verdict": "normative", "duration_ms": 12}
  ]
}
```
Failures also carry `diff` (unified, truncated to 8 KiB) and `exit_code`.
Results are sorted by test ID; JSON key order is stable.
`corpus.php-src.tag` is the newest php-src release when the run starts.
`--php-src <tag>` overrides it for local reproduction only; the results
repository rejects such runs as submissions.

## 7. Runner

Statuses: `pass`, `fail`, `skip`, `xfail`, `xpass`, `missing-capability`
(extension or SAPI absent), `unsupported` (section not implemented by Accord),
`timeout`, `crash` (signal or abnormal exit), `harness-error`.

Sections: TEST, DESCRIPTION, CREDITS, SKIPIF, EXTENSIONS, INI, ENV,
ARGS, STDIN, FILE, FILEEOF, FILE_EXTERNAL, EXPECT, EXPECTF, EXPECTREGEX,
EXPECT_EXTERNAL, EXPECTF_EXTERNAL, CLEAN, XFAIL, CONFLICTS, CAPTURE_STDIO,
WHITESPACE_SENSITIVE, FLAKY; for web requests GET, POST, POST_RAW, PUT, COOKIE, CGI,
GZIP_POST, DEFLATE_POST, EXPECTHEADERS; PHPDBG; REDIRECTTEST, which passes if a test in
the other directory passes and none fails.
XLEAK → always `zend-artifact`.

Behavior:
- One process per test, fresh temp dir. SKIPIF, FILE and CLEAN run on the engine under test.
- Output normalization and EXPECTF placeholders (%e %s %S %a %A %w %i %d %x %f %c %r…%r)
  match `run-tests.php` at the run's php-src tag.
- Default timeout 60 s per test; parallel by default (`-j`); CONFLICTS honored.
- Engines are processes only: args, env, stdin, stdout, stderr, exit code.
- Tests that need a server (MySQL, PostgreSQL, Firebird, SQL Server, LDAP, SNMP, DNS) use
  those that `services/` starts, for every engine. Without `--test-env` they are skipped.
- Deterministic env: TZ=UTC and LC_ALL=C unless the test sets ENV; no network unless flagged.
- New php-src releases: Accord tracks `run-tests.php` changes in each release.
  Until the runner supports a new release, runs resolve to the newest supported
  release and the dashboard marks the gap.

M1 validation: on Zend at the php-src release current when M1 is validated
(tag recorded in `docs/runner-deviations.md`), Accord's per-test statuses equal
`run-tests.php` for ≥ 99.5 % of runnable tests in `Zend/tests` and
`ext/standard/tests`. Every remaining difference is listed with its cause in
`docs/runner-deviations.md`.

## 8. Community corpus

- `.phpt` format, same runner, CC0-1.0.
- A new test must pass on the reference engine, or be classified `disputed` /
  `implementation-defined` in the same PR with rationale.
- DESCRIPTION states origin: `origin: bug in <engine> <link>` |
  `doc: <php.net URL>` | `ecosystem: <project> <link>`.
- Bugs found in any engine should become community tests (e.g. an engine whose
  `filter_var(..., FILTER_VALIDATE_EMAIL)` accepts any string).
- Engines may upstream their own tests; they then belong to Accord.

## 9. CLI, CI, dashboard

- `accord run --engine <engine.toml> [--corpus php-src,community] [--filter <glob>] -o results.json`
- `accord compare a.json b.json` — per-test diff between runs or engines
- `accord expect --from results.json` — create/update `expected.toml`
- `accord classify --candidates` — heuristic `zend-artifact` candidates without a reviewed verdict
- `accord classify --check` — fail if classification entries conflict or match no test
- `accord corpus-update` — detect a new php-src release and list its new/changed/removed tests
- `accord report results/*.json -o site/` — static matrix

GitHub Action `accord-conformance/action@v1`: inputs `engine`, `corpus`,
`strict`; uploads `results.json` as an artifact and submits it to the results
repository.

Scheduled jobs:
- nightly: all engines on the latest php-src release, submitted to the results
  repository;
- daily: detect new php-src release tags; on a new tag, run the reference engine
  on it and open a PR listing new/changed tests as `unclassified`.

Dashboard: matrix engine × area (`Zend/tests` subdirs, `ext/*`). Score =
`normative` + `disputed` + `unclassified`, without the tests that the reference
engine does not run on the same php-src release (`skip`, `missing-capability`
or `xfail` in its newest run); those and the excluded verdicts are in separate
columns; every cell links to raw JSON and shows the engine's corpus lag;
every page shows all recorded refs.

Results repository `accord-conformance/results`: stores every submission's
results JSON, append-only, and publishes the dashboard on GitHub Pages with
the current matrix (each engine's latest submission) and history (score and
corpus lag per engine over time).

## 10. Milestones

| # | Scope | Done when |
|---|---|---|
| M0 | Workspace, CI (fmt, clippy -D warnings, tests), schemas, CODEOWNERS | `accord --help` works; schema validation runs in CI |
| M1 | phpt parser, EXPECTF, CLI execution, Zend adapter | §7 validation criterion met |
| M2 | php-rust and zphp adapters, expectation gate, `compare`, Action | both engines run nightly with green gate |
| M3 | Classification files, heuristics, affiliation CI check | all heuristic candidates in `Zend/tests` reviewed |
| M4 | Community corpus rules in CI | first 20 tests from real engine bugs |
| M5 | Results repository, static dashboard on GitHub Pages | current and historical matrix published from the results repository |
| M6 | Differential mode: arbitrary snippets on reference + engine | seeded from engines' own differential suites |
| M7 | Ecosystem tier in containers (MySQL/PostgreSQL) | Drupal core unit, then kernel tests; then WordPress, Symfony, Composer; results by test name |

## 11. Licensing

- Harness code: MIT OR Apache-2.0.
- `corpus/community/`: CC0-1.0.
- php-src tests: consumed via submodule under their own license, never copied.

## 12. Open questions

- Final name and org handle (check GitHub and crates.io).
- Does "latest php-src" mean the newest release tag (assumed in this spec) or `master` HEAD?

## 13. Decisions

- 2026-12-07: Closed-source engines are not accepted (§2).
- 2026-12-07: Results live in a separate repository with a GitHub Pages
  dashboard showing current and historical comparison (§9).
- 2026-12-07: No fixed php-src pin per PHP minor. Each submission runs against
  the latest php-src release at submission time, so results show how current
  each engine keeps (§1, §3, §6, §7, §9).
