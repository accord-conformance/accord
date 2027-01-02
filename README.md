# Accord

A neutral conformance harness for PHP engines. Accord runs one corpus of `.phpt`
tests against many PHP implementations as black boxes and publishes comparable,
reproducible results at <https://accord-conformance.github.io/results/>.

[`SPEC.md`](SPEC.md) describes the design and is the source of truth.

## Status

Milestone M2: every night, Accord runs php-src's command-line tests on [php-rust](engines/php-rust),
[zphp](engines/zphp) and the reference engine, [Zend](engines/zend). On Zend, its results match php-src's
own `run-tests.php`; see [the comparison](docs/runner-deviations.md). Verdicts are in progress (M3): those for
`Zend/tests` are in [`classification/`](classification), and [the other candidates](docs/classification-candidates/php-8.6.1.md)
are still to be reviewed. Until then, a failure can also mean that a test checks something specific to Zend.

## Running tests

    cargo run --release -p accord-cli -- run --engine engines/zend/engine.toml \
        --filter 'php-src:Zend/tests/**' -o results.json

This checks out the newest php-src release into `corpus/php-src`, builds the engine into
`target/engines` the first time, and runs the tests. Building Zend PHP needs packages, which
[`engines/zend/setup.sh`](engines/zend/setup.sh) installs on Ubuntu. Without `--filter`, every test runs,
php-src's and [Accord's own](corpus/community).

- `--corpus community` runs only Accord's own tests, and `--corpus php-src` only php-src's.
- `--binary <program>` uses a program that is already built.
- `--php-src <tag>` uses an older release, to reproduce a result.
- `--test-env services/env.toml` lets the tests use the servers below. Without it, tests that need one
  are skipped.

**Tests are programs that run with your permissions.** Use a container or a spare user account, and
do not run them as root, because some tests behave differently then. Some tests send signals, and an
engine that gets one of them wrong can end all your processes, including Accord. To prevent that, start
Accord as root and let it run the tests as a user that has no other processes. That user must be able
to read the engine.

    sudo useradd --system --uid 61000 accord-tests
    sudo target/release/accord run --user "$(id -u accord-tests):$(id -g accord-tests)" \
        --engine engines/zphp/engine.toml

### Servers

About 1,400 tests talk to a server: MySQL, PostgreSQL, Firebird, SQL Server, LDAP, SNMP or DNS.
[`services/`](services) starts them on Ubuntu, in the same way for every engine and with the
configuration that php-src uses. It needs Docker and changes the system, so use it on a throwaway machine:

    sudo services/install.sh
    sudo services/start.sh

To see what differs between two result files, of two engines or two runs:

    cargo run --release -p accord-cli -- compare a.json b.json

## Known failures

`engines/<name>/expected.toml` lists the tests that an engine is known to fail. To update it:

    cargo run --release -p accord-cli -- expect --from results.json

This adds the tests that failed (`fail`, `crash`, `timeout` or `harness-error`), removes those that no
longer do, and keeps the reasons and links of the others. Listed tests that did not run stay in the
file. Repeat `--from` with several runs to also list tests that fail only sometimes.

With `--check`, the command changes nothing and fails if a test failed that is not listed. A listed
test that passed is a warning, or an error with `--strict`.

## Tests that check Zend's internals

Some tests cannot be fair to another engine, because they check something inside Zend. To list the tests
that may be of that kind, with the heuristics of SPEC §3:

    cargo run --release -p accord-cli -- classify --candidates --from results.json -o candidates.md

`--from` adds the status of each candidate in that run, and can be repeated.
[The candidates in php-8.6.1](docs/classification-candidates/php-8.6.1.md) come from this command and
[the results of 2026-12-29](https://github.com/accord-conformance/results/tree/main/submissions). The list
excludes nothing: a test that Zend runs stays in the score until a reviewed entry in `classification/`
says otherwise.
Each `.toml` file there can hold many entries:

    [[entry]]
    match = "php-src:Zend/tests/partial_application/pipe_optimization_*.phpt"
    verdict = "zend-artifact" # or "normative", to keep the tests in the score and off the list
    rationale = "compares Zend's compiled code"

`accord run` writes these verdicts into its results. `accord classify --check` finds entries that
contradict each other or match no test, and runs on every pull request that changes them.
SPEC §2 says who may approve one.

## Nightly run

[`nightly.yml`](.github/workflows/nightly.yml) runs every engine on the newest php-src release, checks it
against `expected.toml`, and compares it with Zend. The result files and the comparisons are attached
to the workflow run. The [results repository](https://github.com/accord-conformance/results) collects them
from there every day.

It runs the commit that `engine.toml` names. To test a newer version of an engine, change `rev` and
update `expected.toml` in the same pull request. A new php-src release can also turn the run red,
because its new tests are not listed yet.

## Using Accord in an engine's own CI

    - uses: accord-conformance/accord/action@main
      with:
        engine: zphp
        binary: zig-out/bin/zphp

| Input | Meaning |
|---|---|
| `engine` | an engine in [`engines/`](engines), or the path of an `engine.toml` with `expected.toml` next to it |
| `binary` | the program to test; without it, Accord builds the commit in `engine.toml` |
| `corpus` | `php-src`, `community` (Accord's own tests), or both, which is the default: `php-src,community` |
| `filter` | run only tests whose ID matches |
| `strict` | `true` to fail also when a listed test passes |

The result file is attached to the workflow run, and its path is the output `results`.

## Daily php-src check

Every day, [`php-src-update.yml`](.github/workflows/php-src-update.yml) looks for a
php-src release newer than the one in [`corpus/php-src.toml`](corpus/php-src.toml).
When there is one, it runs the reference engine on the new release and opens a pull request with:

- the new, changed and removed tests;
- how many tests passed on the reference engine, and which did not;
- whether php-src's own test runner changed, so that Accord's may need an update.

Merging it records the release as reviewed. `corpus/php-src.toml` does not pin runs, which use the
newest release. Only the highest stable version counts: a patch for an older branch, such as 8.5.15
after 8.6.1, does not open a pull request.

The workflow needs the setting "Allow GitHub Actions to create and approve pull requests",
under Settings > Actions > General, in the organization and in this repository.

To run only the release check: `cargo run -p accord-cli -- corpus-update`

## Community tests

[`corpus/community/`](corpus/community) has Accord's own tests, which anyone can add to. The first ones come from real bugs in
the engines. [Its README](corpus/community/README.md) has the rules.

## Adding an engine

`engines/<name>/engine.toml` describes how to get and run an engine (SPEC §6). `accord run` checks out
`source.build.repo` at `rev` and runs `script`, which is next to `engine.toml`, in that directory.
The script must install the engine into `$ACCORD_OUT`, so that `$ACCORD_OUT/<run.binary>` exists.
`setup.sh`, also next to `engine.toml`, is optional: it installs what the build needs on Ubuntu, and only
CI runs it. `[probe]` holds the commands that print the engine's extensions and version.
`rev` is a commit. Only the reference engine uses `"corpus"`, the php-src commit under test.

## File formats

Each format has a JSON Schema in [`schemas/`](schemas), and `cargo test` checks every
committed file against its schema.

| File | Schema |
|---|---|
| `engines/<name>/engine.toml` | `engine.schema.json` |
| `engines/<name>/expected.toml` | `expected.schema.json` |
| `engines/<name>/divergences.toml` | `divergences.schema.json` |
| `classification/*.toml` | `classification.schema.json` |
| `corpus/php-src.toml` | `php-src.schema.json` |
| result files | `result.schema.json`, the same file as in [accord-conformance/results](https://github.com/accord-conformance/results) |

## Development

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

## License

The harness is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Tests in `corpus/community/` are CC0-1.0.
