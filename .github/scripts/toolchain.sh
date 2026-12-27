#!/bin/sh
# Installs the toolchain of rust-toolchain.toml and names it for the rest of the
# job. Some dependencies carry a rust-toolchain.toml of their own, and cargo
# compiles each in its folder. Without the name, a cargo that rustup did not
# start, as the one `target/debug/xtask` runs, lets rustup take that file.
set -eu

rustup toolchain install
echo "RUSTUP_TOOLCHAIN=$(rustup show active-toolchain | cut -d ' ' -f 1)" >> "$GITHUB_ENV"
