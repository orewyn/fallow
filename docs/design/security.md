# Security standards

Secure by default: a fresh install is safe, and every weaker setting is a choice that the admin makes and the program logs.

State here the threat model of this project: who controls which input, and what they must not reach. A change that adds a reader of outside input, a listener, a queue or a config key updates it.

## Rules

- **type**: outside input is decoded once into valid types.
- **lint**: no `unwrap`, `expect` or `panic` outside tests; no unbounded channel; no `reqwest` body read without a limit.
- **review**: a length or count from outside is a claim: check it against a limit before memory is reserved for it.
- **review**: a number from outside is finite and in range; use checked arithmetic on it.
- **review**: every queue has a bound, every wait on a peer a timeout, and a limit that one peer reaches never costs another.
- **review**: secrets never reach a log, an error message or a `Debug` output. Compare them in constant time.
- **review**: a path built from outside data stays inside its configured folder.
- **check** (`cargo deny check` in [GitHub Actions](../guides/github-actions.md), and by hand): no yanked crate, no unknown registry or git source, no wildcard version, only the listed licences. Run it when `Cargo.lock` changes.
