<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="docs/brand/fallow-wordmark-on-light.svg" width="360">
</picture>

# fallow

by orewyn

Vanilla features that a server runs without and a survival server wants.

fallow is an [orewyn](https://github.com/orewyn/orewyn) plugin. What an instance needs in order to run stays in orewyn; what only a survival server wants belongs here, so that a minigame server can leave it out. [The boundary](docs/design/boundary.md) says what goes where, and [the plugins and libraries](docs/design/plugins.md) lists the parts.

Status: world generation works in game, with `generator = "fallow:world-gen"` ([how](docs/design/plugins.md#the-generator)). [Statistics](plugins/fallow-statistics) are counted in part. [Hunger](plugins/fallow-hunger) runs from its plugin. [Copper](plugins/fallow-copper) ages from its plugin. [Growth](plugins/fallow-growth) runs crops, trees, spreading, decay and most bone meal from its plugin. [Fire](plugins/fallow-fire) spreads and burns from its plugin. [Redstone](plugins/fallow-redstone) circuits run from its plugin. [Portals](plugins/fallow-portals) are lit and filled with eyes by their plugin; travel stays in orewyn. [Daylight](plugins/fallow-daylight) can run the day and the weather, beds, respawn anchors and the skipped night. [Commands](plugins/fallow-commands) has `/difficulty`, `/gamerule`, `/setworldspawn`, `/weather` and `/worldborder` so far. [Fishing](plugins/fallow-fishing) holds rules; its plugin catches nothing yet. The other parts are still empty. Each part is one package in `plugins/`, and `fallow` holds every plugin.

## Develop

Rust is pinned in `rust-toolchain.toml`. The tests need [cargo-nextest](https://nexte.st): `cargo install cargo-nextest --locked`.

The plugin SDK comes from the private repository [orewyn/orewyn](https://github.com/orewyn/orewyn), so git needs access to it.

Install the plugin tool, once:

```sh
cargo install --git https://github.com/orewyn/orewyn orewyn --bin cargo-orewyn --no-default-features --features cargo-orewyn --locked
```

The tests run a real instance, which needs Minecraft's data: the first test run of `cargo xtask check` (`--changed`, without `--fast`) extracts it into the SDK's checkout, which needs Java 25 or newer (`JAVA=<path>` picks it). `cargo orewyn test` in the folder of a plugin works after that.

`cargo orewyn build --release` writes the packages to `target/orewyn/`. Without `--release` world generation is many times slower. Copy `fallow.wasm` into the `plugins/` folder of an instance for every part, or `fallow-<part>.wasm` for one part. An instance that has both does not start.

```sh
cargo xtask check --changed --fast
```

It lints what you changed and installs the git hooks. Run only the tests you wrote; the main branch runs the rest. [The benchmarks guide](docs/guides/benchmarks.md) says how to measure world generation. [CONTRIBUTING.md](CONTRIBUTING.md) says how to make a change.

## Licence

[MIT](LICENSE).
