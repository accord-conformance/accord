# Accord

A neutral conformance harness for PHP engines. Accord runs one corpus of `.phpt`
tests against many PHP implementations as black boxes and publishes comparable,
reproducible results at <https://accord-conformance.github.io/results/>.

[`SPEC.md`](SPEC.md) describes the design and is the source of truth.

## Status

Milestone M0: the workspace, command line, file formats and CI are in place.
**Accord can't run tests on an engine yet.** That is milestone M1.

## File formats

Each format has a JSON Schema in [`schemas/`](schemas), and `cargo test` checks every
committed file against its schema.

| File | Schema |
|---|---|
| `engines/<name>/engine.toml` | `engine.schema.json` |
| `engines/<name>/expected.toml` | `expected.schema.json` |
| `engines/<name>/divergences.toml` | `divergences.schema.json` |
| `classification/*.toml` | `classification.schema.json` |
| result files | `result.schema.json`, the same file as in [accord-conformance/results](https://github.com/accord-conformance/results) |

## Development

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

## License

The harness is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Tests in `corpus/community/` are CC0-1.0.
