#!/bin/sh
# Installs the `cargo orewyn` of the SDK commit $SDK_COMMIT and puts Minecraft's
# data into the SDK's checkout, where the test harness reads it. Both are kept in
# .cache/sdk, so only a new SDK commit makes them again. Needs Java 25 or newer.
# `sdk.sh tool` installs only the tool and needs no Java.
set -eu

kept="$PWD/.cache/sdk"
if [ ! -x "$kept/bin/cargo-orewyn" ]; then
    cargo install --locked --root "$kept" --git https://github.com/orewyn/orewyn --rev "${SDK_COMMIT:?}" \
        orewyn --bin cargo-orewyn --no-default-features --features cargo-orewyn
fi
echo "$kept/bin" >> "${GITHUB_PATH:?}"
if [ "${1:-}" = tool ]; then exit 0; fi

manifest=$(cargo metadata --locked --format-version 1 |
    jq -r '.packages[] | select(.name == "orewyn-sdk") | .manifest_path')
sdk=${manifest%/crates/*}
if [ ! -d "$kept/vanilla" ]; then
    version=$(sed -n 's/^pub const VERSION_NAME: &str = "\(.*\)";$/\1/p' "$sdk/crates/orewyn/src/version.rs")
    (cd "$sdk" && cargo xtask extract-data --version "$version")
    cp -R "$sdk/data/vanilla" "$kept/vanilla.part"
    mv "$kept/vanilla.part" "$kept/vanilla"
elif [ ! -d "$sdk/data/vanilla" ]; then
    mkdir -p "$sdk/data"
    cp -R "$kept/vanilla" "$sdk/data/vanilla"
fi
