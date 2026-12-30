# ADR-0660. A release each week, with the version from the labels

## Context

Users need versions to install and to compare. A version that a person picks, or that a commit title implies, differs from what the labels of the pull requests say.

## Decision

- A workflow makes a GitHub release each Friday at 01:00 in London, and by hand.
- It releases the newest commit of main whose tests passed.
- The labels of the merged pull requests decide the version. In v0, `breaking` raises the minor version and every other change the patch version. After v1, `breaking` raises the major version, `feature` the minor version and every other change the patch version.
- Only a file `VERSION` that holds `1` makes v1.0.0.
- The notes are the titles of the commits, with links to their pull requests.
- A release has the package that holds every part, and one for each part. The examples are not in it.
- The files are not signed. `SHA256SUMS` holds their checksums.

## Consequences

- A pull request without the label `breaking` can break users in a patch version: nothing else is read.
- A checksum shows a damaged download. It does not show who built the file.
- main never holds the version of a release.
