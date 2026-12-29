#!/bin/sh
# Builds phpr. Runs in a checkout of its repository and installs into $ACCORD_OUT.
# setup.sh installs what this needs on Ubuntu. rustup installs the compiler version that the
# repository asks for.
set -eu
cd php-rust
# As in the engine's own packages: Oniguruma from the crate, not from the system.
RUSTONIG_STATIC_LIBONIG=1 cargo build --release --locked -p php-cli --target-dir target
install -D target/release/phpr "$ACCORD_OUT/bin/phpr"
