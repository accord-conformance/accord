# Accord

A neutral conformance harness for PHP engines. Accord runs one corpus of `.phpt`
tests against many PHP implementations as black boxes and publishes comparable,
reproducible results at <https://accord-conformance.github.io/results/>.

[`SPEC.md`](SPEC.md) describes the design and is the source of truth.

## Status

Milestone M0: the workspace, command line, file formats and CI are in place.
**Accord can't run tests on an engine yet.** That is milestone M1.

## Daily php-src check

Every day, [`php-src-update.yml`](.github/workflows/php-src-update.yml) looks for a
php-src release newer than the one in [`corpus/php-src.toml`](corpus/php-src.toml).
When there is one, it opens a pull request that lists the new, changed and removed
tests, and says whether php-src's own test runner changed. Merging it records the
release as reviewed. `corpus/php-src.toml` does not pin runs, which use the newest release.

- Only the highest stable version counts. A patch for an older branch, such as
  8.5.15 after 8.6.1, does not open a pull request.
- The reference engine is not run on the new release yet. That needs M1.
- The workflow needs the setting "Allow GitHub Actions to create and approve pull requests",
  under Settings > Actions > General, in the organization and in this repository.

To run the check yourself:

    cargo run -p accord-cli -- corpus-update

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
