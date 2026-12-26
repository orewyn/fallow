# i0147. Actions are locked in a lockfile

Status: accepted (changes [ADR i0135](i0135-github-actions-check-pull-requests.md))

## Context

ADR i0135 pinned each action to a commit in the workflow. That leaves open what an action itself uses, and says nothing about the repository behind the name. GitHub's [lockfile for workflows](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles) covers both.

## Decision

- Workflows and the actions of this repository name an action by its full version tag.
- `.github/workflows/actions.lock`, written by `gh actions-lock` and never by hand, holds the commit of each action, of what it uses, and the identity of its repository. Every workflow is in it.
- The job `Lint` runs `gh actions-lock --verify`.
- Tools that a workflow downloads stay pinned to a checksum in `install-tool.sh`.

## Consequences

- The runner refuses an action that the lockfile does not name, so a changed `uses:` needs `gh actions-lock` in the same commit.
- Dependabot updates the version and the lockfile together.
- A release tag that moves upstream fails `Lint` until someone has looked at it.
