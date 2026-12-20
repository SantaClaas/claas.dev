# 0005 Releases with Changesets

**Status:** Accepted, 2026-12-20.

## Context

Each package has its own version (see [0004](0004-npm-packages.md)), and projects need a changelog to know what an update brings. The author doesn't want release information in commit messages, as conventional commits put it there (the author, 2026-12-19).

## Decision

Releases go through [Changesets](https://github.com/changesets/changesets) (the author, 2026-12-19):

1. A pull request that changes a package adds a short Markdown file to `.changeset/` naming the package, whether the change is a patch, minor or major, and a sentence on why.
2. A workflow keeps a release pull request open that collects those files into each package's `CHANGELOG.md` and version.
3. Merging it publishes the changed packages to npm, staged for an approval first (see [0008](0008-releases.md)).

## Alternatives

- **Conventional commits with a tool that reads them**, such as semantic-release. Rejected: it attaches metadata to Git that belongs elsewhere (the author, 2026-12-19).
- **Versions and tags by hand.** Not recorded why it lost.

## Consequences

- **The changelog is written by people, per change**, in the pull request that makes it, where a review can read it.
- **Changesets is a dependency** of the repository, and its line goes where the repository lists its dependencies' reasons.
