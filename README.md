# Accord

A neutral conformance harness for PHP engines. Accord runs one corpus of `.phpt`
tests against many PHP implementations as black boxes and publishes comparable,
reproducible results at <https://accord-conformance.github.io/results/>.

[`SPEC.md`](SPEC.md) describes the design and is the source of truth.

## Status

Milestone M1: Accord runs php-src's command-line tests on the reference engine, and its
results match php-src's own `run-tests.php`. See [the comparison](docs/runner-deviations.md).
Adapters for other engines are next (M2). Tests that need CGI are not supported yet.

## Running tests

    cargo run --release -p accord-cli -- run --engine engines/zend/engine.toml \
        --filter 'php-src:Zend/tests/**' -o results.json

This checks out the newest php-src release into `corpus/php-src`, builds the engine into
`target/engines` the first time, and runs the tests. Building Zend PHP needs the packages listed in
[`engines/zend/build.sh`](engines/zend/build.sh). Without `--filter`, every test runs.

- `--binary <program>` uses a program that is already built.
- `--php-src <tag>` uses an older release, to reproduce a result.

**Tests are programs that run with your permissions.** Use a container or a spare user account, and
do not run them as root, because some tests behave differently then.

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

## Adding an engine

`engines/<name>/engine.toml` describes how to get and run an engine (SPEC §6). `accord run` checks out
`source.build.repo` at `rev` and runs `script`, which is next to `engine.toml`, in that directory.
The script must install the engine into `$ACCORD_OUT`, so that `$ACCORD_OUT/<run.binary>` exists.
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
