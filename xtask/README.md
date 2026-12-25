# xtask

Developer tasks, run with `cargo xtask <task>`.

| Module | Holds |
|---|---|
| `check` | `cargo xtask check`, which crates a change reaches and which tests its files select |
| `standards` | The coding standards that clippy cannot see, and the layout of the parts and what they depend on |
| `merge` | `cargo xtask merge` and `cargo xtask main`, which pause merges while main fails |
| `commit_msg` | The commit-msg hook |
| `hooks` | Installs the git hooks in `.githooks/` |
| `workspace` | The members of the workspace, read with `cargo metadata` |
