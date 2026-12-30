#!/bin/sh
# Runs one shard of what `cargo xtask shards` built: shards/shard-$SHARD names on
# each line a package and the filter of its tests, and shards/<package>.tar.zst
# holds those tests built. With NO_FAIL_FAST set every test runs, else the first
# failure ends the shard. Each package gets the environment that
# `cargo orewyn test` gives it (xtask/src/check/shards/package.rs).
set -eu

# The harness and the unit tests read Minecraft's data here.
ln -sfn .cache/sdk data
export OREWYN_DATA_DIR="$PWD/.cache/sdk/vanilla"
export OREWYN_PACKAGE_DIR="$PWD/target/orewyn"
# The archives leave out this folder, which cargo makes for the tests.
mkdir -p target/tmp
failed=0
tab=$(printf '\t')
while IFS="$tab" read -r package filter; do
    # The input of the loop is not the tests' to read.
    OREWYN_PACKAGE="$OREWYN_PACKAGE_DIR/$package.wasm" \
        cargo nextest run --archive-file "shards/$package.tar.zst" --extract-to . \
        --extract-overwrite ${NO_FAIL_FAST:+--no-fail-fast} -E "$filter" </dev/null || {
        [ -n "${NO_FAIL_FAST:-}" ] || exit 1
        failed=1
    }
done < "shards/shard-${SHARD:?}"
exit "$failed"
