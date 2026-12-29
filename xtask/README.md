<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# xtask

by orewyn

Developer tasks, run with `cargo xtask <task>`.

| Module | Holds |
|---|---|
| `check` | `cargo xtask check`, which crates a change reaches and which tests its files select |
| `standards` | The coding standards that clippy cannot see, and the layout of the parts and what they depend on |
| `merge` | `cargo xtask merge` and `cargo xtask main`, which pause merges while main fails |
| `record` | `cargo xtask record`, which records what the vanilla server does in the cases of a part ([guide](../docs/guides/recordings.md)) |
| `bench_world_gen` | `cargo xtask bench-world-gen`, the speed of world generation ([guide](../docs/guides/benchmarks.md)) |
| `client_check` | `cargo xtask client-check`, which keeps screenshots of the real client in all three dimensions ([guide](../docs/guides/client-check.md)) |
| `commit_msg` | The commit-msg hook |
| `hooks` | Installs the git hooks in `.githooks/` |
| `workspace` | The members of the workspace, read with `cargo metadata` |
