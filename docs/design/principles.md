# Principles and engineering rules

These rules apply to every change.

## Principles

- **YAGNI**: build only what is needed now.
- **KISS**: the simplest design that meets the acceptance criteria.
- **DRY**: one source of truth for each fact. Extract shared code at the third copy. Generated code is exempt.
- **Single responsibility**: one purpose for each crate and module, stated in the crate README.
- **Open/closed**: extend through traits only at real extension points.
- **Liskov substitution**: every trait implementation keeps the trait's documented contract.
- **Interface segregation**: small traits with few methods.
- **Dependency inversion**: crates depend on neutral types. A trait needs two implementations, a crate boundary or a test seam.
- **Illegal states unrepresentable**: typestate for states, newtypes for IDs and units, enums instead of booleans or strings.
- **Parse, do not validate**: decode outside input once into valid types. Later code never checks it again.
- **Fail fast**: stop at the first bad input with a clear reason.
- **Least privilege**: private by default, the smallest public API.

## Idiomatic Rust

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) and the [coding standards](coding-standards.md).
- `thiserror` in libraries, `anyhow` only in binaries and xtask. Each error says what failed and with which input.
- Logs use `tracing`.

## Reliability

- Secure by default: see the [security standards](security.md).
- Every network wait has a timeout.
- No blocking calls in async code. Tasks are safe to cancel.
- Channels and queues are bounded.

## Reuse and repeatability

- Before new code, search for code that does the job and extend it. A second copy of a mechanism needs an ADR that says why.
- A mechanism that more than one part needs lives in its own module or crate with a documented public API, not inside its first user.
- Many similar things are one shared engine plus data or a small file each, with a coverage test that fails when one is missing.
- Every result can be produced again: fixed seeds, ordered iteration, pinned tool versions, and one command for each generated file.
