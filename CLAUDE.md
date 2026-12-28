# CLAUDE.md

SPEC.md is the source of truth. If code and spec disagree, stop and ask.

Work milestone by milestone (SPEC §10). Do not start the next milestone until
the current one meets its "Done when" criterion; report status against it.

## Rules
- Rust stable, edition 2024. Before every commit: `cargo fmt`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Never edit `corpus/php-src/`. Never link, embed or FFI-call any PHP engine;
  engines are external processes only.
- Any format change: update `schemas/`, docs, and add a fixture test.
- phpt parser, normalization and EXPECTF matcher: test-first. Port behavior from
  `run-tests.php` at the php-src release the runner targets and cite its line ranges in comments.
- Never add or change classification entries. You may only generate candidate lists.
- Allowed dependencies: serde, toml, serde_json, clap, regex, similar, rayon,
  tempfile, jsonschema, tokio (process only). Ask before adding others.
- Output must be deterministic: sorted test IDs, stable JSON key order.
- Conventional Commits, one logical change per commit.

## Commands (once implemented)
- `cargo run -p accord-cli -- run --engine engines/zend/engine.toml --filter 'php-src:Zend/tests/**'`
- `cargo run -p accord-cli -- compare a.json b.json`
