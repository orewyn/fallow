#!/bin/sh
# Installs the `cargo orewyn` of the SDK commit $SDK_COMMIT and puts Minecraft's
# data into the SDK's checkout, where the test harness reads it. Both are kept in
# .cache/sdk, with what each was made from beside it. A new SDK commit compiles
# only the tool again, from what target/sdk-tool holds; the data is made again
# when the SDK names it differently. Needs Java 25 or newer.
# `sdk.sh tool` installs only the tool and needs no Java.
set -eu

kept="$PWD/.cache/sdk"
if [ "$(cat "$kept/tool" 2>/dev/null)" != "${SDK_COMMIT:?}" ]; then
    # Cargo takes what a kept build folder holds of another commit as current,
    # and installs that tool again, so the SDK's own crates are built anew.
    rm -rf "$PWD"/target/sdk-tool/release/.fingerprint/orewyn*
    CARGO_TARGET_DIR="$PWD/target/sdk-tool" cargo install --locked --force --root "$kept" \
        --git https://github.com/orewyn/orewyn --rev "$SDK_COMMIT" \
        orewyn --bin cargo-orewyn --no-default-features --features cargo-orewyn
    echo "$SDK_COMMIT" > "$kept/tool"
fi
echo "$kept/bin" >> "${GITHUB_PATH:?}"
if [ "${1:-}" = tool ]; then exit 0; fi

manifest=$(cargo metadata --locked --format-version 1 |
    jq -r '.packages[] | select(.name == "orewyn-sdk") | .manifest_path')
sdk=${manifest%/crates/*}
# An SDK from before it had this script makes the data for each commit.
data=$(cd "$sdk" && .github/scripts/data-key.sh 2>/dev/null || echo "$SDK_COMMIT")
if [ "$(cat "$kept/data" 2>/dev/null)" != "$data" ]; then
    version=$(sed -n 's/^pub const VERSION_NAME: &str = "\(.*\)";$/\1/p' "$sdk/crates/orewyn-model/src/version.rs")
    (cd "$sdk" && cargo xtask extract-data --version "$version")
    rm -rf "$kept/vanilla"
    cp -R "$sdk/data/vanilla" "$kept/vanilla"
    echo "$data" > "$kept/data"
elif [ ! -d "$sdk/data/vanilla" ]; then
    mkdir -p "$sdk/data"
    cp -R "$kept/vanilla" "$sdk/data/vanilla"
fi
