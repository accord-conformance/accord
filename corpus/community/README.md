# Community tests

Tests that Accord owns (SPEC §8), next to php-src's own. `accord run` runs both. To run only these:

    cargo run --release -p accord-cli -- run --engine engines/zend/engine.toml --corpus community

To add one, write `<area>/<name>.phpt` in php-src's
[test format](https://github.com/php/php-src/blob/master/docs/source/miscellaneous/writing-tests.rst). It should check one behavior
that PHP documents, print little, and need no network. Do not copy a test from php-src or an engine,
because its license does not allow CC0.

`--DESCRIPTION--` must have exactly one line that says where the test comes from:

| Origin | Line |
|---|---|
| A bug in an engine | `origin: bug in <engine> <link>`, to an issue, a commit, or the code at a commit |
| PHP's manual | `doc: https://www.php.net/...` |
| A project that needs the behavior | `ecosystem: <project> <link>` |

`cargo test` checks this. The Community workflow runs the tests on every engine: a test must pass on Zend, or
have the verdict `disputed` or `implementation-defined` in `classification/` in the same pull request.
If another engine fails it, add it to that engine's `expected.toml` with `accord expect`.

A test about a bug stays when the bug is fixed.

The files in this directory are dedicated to the public domain under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
