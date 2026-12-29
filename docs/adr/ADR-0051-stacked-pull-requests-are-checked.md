# ADR-0051. Stacked pull requests are checked like the others

## Context

`check.yml` ran only for pull requests to main. One whose base is the branch of another pull request showed a failure only after that one had merged. The checks compare a change with `origin/main`, so in a stack they would also judge the pull requests below.

## Decision

`check.yml` runs for a pull request to any branch, with the same jobs. In a pull request, each job that asks what changed first points `origin/main` at the branch that the pull request goes to.

## Consequences

- A stack of ready pull requests takes runners for each of them.
- A push to a lower branch does not run the checks of the ones above it again. The merge queue checks the result.
