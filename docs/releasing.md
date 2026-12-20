# Releasing

How the packages get to npm, and the few steps that need a person. Why it works this way is in [`docs/decisions/0008-releases.md`](decisions/0008-releases.md).

## Every release

1. **A pull request that changes a package adds a changeset**: `pnpm changeset`, then pick the packages, patch, minor or major, and write a sentence on why.
2. **Merge it.** The release workflow opens the "Version Packages" pull request, or updates it, with the new versions and changelogs.
3. **Merge "Version Packages" when you want to release.** The workflow stages the new versions on npm and opens an issue, assigned to you, that lists them.
4. **Approve them** with your two-factor code, dependencies first (the issue lists them in that order):

   ```bash
   npm stage list
   ```

   ```bash
   npm stage approve <stage-id>
   ```

   npm's website can do the same, in the package's Staged Packages tab. Check that each version shows provenance on npm, then close the issue.

### Rejecting a staged version

```bash
npm stage reject <stage-id>
```

The workflow already pushed its tag and created its GitHub release when it staged it, so delete both, with the tag from the release's name:

```bash
gh release delete <tag> --repo SantaClaas/claas.dev --cleanup-tag --yes
```

Then fix what was wrong in a pull request with a changeset, and release again.

## The shared workflows

The reusable workflows in `.github/workflows/check-*.yml` aren't on npm, but they have versions too, through the private package `@claas.dev/workflows` in `packages/workflows/`.

1. **A pull request that changes one adds a changeset for `@claas.dev/workflows`**, as for a package. A check fails the pull request without one. A change to what a workflow takes or does that breaks a caller is a major version.
2. **When "Version Packages" merges**, the release workflow tags that commit with the version, such as `0.1.0`, with no `v`, and creates its GitHub release. Nothing is staged and nothing waits for an approval.
3. **Projects pin the tagged commit** with the tag in the comment, `@<commit> # <version>`, and Dependabot proposes the next one.

## Adding a package

npm only lets a trusted publisher be added to a package that already exists, so a new package's first version is published by hand, once.

1. **Create it** in `packages/<name>/` with `"version": "0.0.0"` and without `"private": true`, with a changeset for its first release, and merge it.
2. **From an up-to-date `main`, logged in to npm** (`npm login`; a login lasts two hours, so log in right before), run:

   ```bash
   pnpm publishing:set-up @claas.dev/<name>
   ```

   It publishes 0.0.0 and asks for your two-factor code, and waits until npm shows it, which can take a few minutes after npm accepted it. Then it deprecates 0.0.0, and the `0.0.0-stage` placeholder npm adds when a new package's first version goes through staging, and makes the release workflow the package's trusted publisher, allowed to stage versions and nothing else. It stops first if you aren't logged in. If a step fails with "404 Not Found" or "E401", the login most likely ran out: npm answers that instead of saying so. Run `npm login` and the same command again; it goes on where it stopped. Add `--dry-run` to see the commands first. Without a name, it does this for every package in `packages/`.

   If it stops partway, run it again: it reads what npm has already, publishes only a package that isn't there, and deprecates only what isn't deprecated yet. Adding the trusted publisher again fails with an error saying the package has one, which means that step is done.
3. **Do what it prints at the end:** set the package's publishing access on npmjs.com to "Require two-factor authentication and disallow tokens", and merge "Version Packages" within two days, before the new trusted publisher expires.

If the trusted publisher expired, revoke it and run the script again:

```bash
npm trust list @claas.dev/<name>
```

```bash
npm trust revoke @claas.dev/<name> --id=<trust-id>
```

## Settings outside the repository

The workflow relies on these, which no file in the repository records:

- **GitHub Actions may open pull requests**, for "Version Packages": Settings › Actions › General › "Allow GitHub Actions to create and approve pull requests", or:

  ```bash
  gh api -X PUT repos/SantaClaas/claas.dev/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=true
  ```

- **Only `main` may use the `npm` environment**: Settings › Environments › `npm` › Deployment branches › Selected branches › `main`, or:

  ```bash
  gh api -X PUT repos/SantaClaas/claas.dev/environments/npm -F "deployment_branch_policy[protected_branches]=false" -F "deployment_branch_policy[custom_branch_policies]=true"
  ```

  ```bash
  gh api -X POST repos/SantaClaas/claas.dev/environments/npm/deployment-branch-policies -f name=main -f type=branch
  ```

- **On npmjs.com, for each package:** the trusted publisher that `pnpm publishing:set-up` adds, and publishing access set to "Require two-factor authentication and disallow tokens".
