#!/bin/sh
# Installs the toolchain of rust-toolchain.toml and makes it the default. Some
# dependencies carry a rust-toolchain.toml that names no channel. In their folder
# rustup takes the default, and without this it updates the runner's `stable` at
# every build.
set -eu

rustup toolchain install
rustup default "$(rustup show active-toolchain | cut -d ' ' -f 1)"
