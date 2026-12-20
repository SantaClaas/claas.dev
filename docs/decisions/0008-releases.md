# 0008 Staged releases through trusted publishing

**Status:** Accepted, 2026-12-20.

## Context

The packages run inside other projects' tooling, with access to their code and, in CI, to their secrets. So whoever can publish a version of a package can run code in every project that installs it. That's how most attacks on npm work: someone steals a maintainer's token, or gets code into a release workflow, and publishes a version nobody wrote.

The author asked for the most secure options for publishing, and has used provenance before (the author, 2026-12-19). The release flow itself is [0005](0005-changesets.md).

## Decision

1. **No stored npm token.** The release workflow proves who it is to npm through OIDC (trusted publishing): npm accepts a publish only from `.github/workflows/release.yml` in this repository, in the GitHub environment `npm`. There's no secret to steal.
2. **Every release is staged, then approved by a person.** The workflow runs `pnpm stage publish` (Changesets' `stagedPublishing`), and a staged version stays private until a maintainer approves it on npmjs.com or with `npm stage approve`, with two-factor authentication. A compromised workflow, or a compromised GitHub account, can stage a version but not release it. The trusted publisher allows only staging, not a direct publish.
3. **Only `main` can publish.** The `npm` environment allows only the `main` branch, and the trusted publisher names the environment. A branch with a changed copy of the workflow gets no token npm accepts.
4. **The job that publishes runs no package code.** One job installs, builds and packs the packages. The publish job only stages those files, after checking them against the hashes in the publish plan. It installs only to get the Changesets CLI, and installing runs no package's scripts (`strictDepBuilds`). Only that job can request the OIDC token.
5. **No caches in the release workflow**, so nothing a pull request put in a cache reaches it.
6. **Provenance on every version.** npm adds it by itself to a trusted publish from a public repository: anyone can check which commit and workflow built a version.
7. **Tokens can't publish at all.** Each package's publishing access is set to "Require two-factor authentication and disallow tokens", so even a token the author creates by mistake can't publish.

The first version of each package has to be published once by hand, because npm only lets a trusted publisher be added to a package that exists. That version is `0.0.0`, published from the author's machine with two-factor authentication and then deprecated, and the workflow publishes everything after it. `pnpm publishing:set-up` does those steps, and [`docs/releasing.md`](../releasing.md) lists every step a person takes, so none of it has to be remembered.

## Alternatives

- **A token in a repository secret.** Rejected: it's the long-lived secret trusted publishing exists to remove, and anyone who can push a workflow to the repository can read it.
- **Publishing directly, with a required reviewer on the `npm` environment instead of staging.** Rejected: the approval happens on GitHub, so a compromised GitHub account can approve it. Staging asks for npm's two-factor authentication, which GitHub can't give.
- **One job that builds and publishes**, as Changesets' combined action does. Rejected: the build would run with the right to publish.

## Consequences

- **Every release waits for the author** to approve each staged version on npm. The workflow opens an issue assigned to them that lists the staged versions and how to approve them. Changesets stages the packages in the order they depend on each other, so approving them in that order keeps every version installable.
- **The tags and GitHub releases are created when the versions are staged**, before they're approved. A version that is rejected leaves a tag to delete by hand.
- **The "Version Packages" pull request gets no checks.** GitHub doesn't run workflows for a pull request its own token opened. It only changes versions and changelogs, which the checks on `main` cover after it merges.
- **The repository's settings carry part of this:** GitHub Actions has to be allowed to open pull requests, the `npm` environment must allow only `main`, and npm's trusted publisher and publishing access are set per package on npmjs.com. They aren't in the repository, so a review can't see them change.
- **A new trusted publisher expires** if nothing publishes through it within two days, so it's set up right before the first release from CI.
- **It needs GitHub's hosted runners**, since npm doesn't accept trusted publishing from self-hosted ones.
