---
paths:
  - ".github/**"
---

<!-- Copied from @claas.dev/guidelines by `claas-dev-guidelines sync`; don't edit it here.
Change the shared text in claas.dev (packages/guidelines/guidelines/workflows.md), and this project's
additions in workflows.in-this-project.md beside this file. -->

# GitHub Actions

How the workflows in `.github/workflows/` are written. It adds to [`principles.md`](principles.md), which always applies.

- **Every action is pinned to a commit hash, with its version in a comment at the end of the line:** `uses: actions/checkout@<hash> # v7.0.1`. A moved tag then can't change what runs. A container image is pinned the same way, by digest, and so is a shared workflow from another repository.
- **The shared workflows come first.** claas.dev's reusable workflows ([`.github/workflows/`](https://github.com/SantaClaas/claas.dev/tree/main/.github/workflows) in claas.dev) check the JavaScript, the Rust, the Rust dependencies and the workflows themselves. A project calls them by commit hash and passes what differs as inputs, and keeps a job of its own only for what they don't do, such as a build that gets deployed.
- **CI lints the workflows** with actionlint and zizmor (pedantic, configured in `.github/zizmor.yml`). zizmor also checks that each hash is the commit of the version in its comment, so update both together.
- **Least privilege.** The workflow grants no permissions (`permissions: {}`) and each job asks only for what it needs, with a comment saying why. A job that calls a shared workflow grants what that workflow's jobs ask for, which they can't raise. Checkouts don't keep the token (`persist-credentials: false`).
- **A cache that a pull request could fill must not reach the build that gets deployed**, so the pnpm cache is only used on pull requests, and a job that builds what gets deployed uses none.
- **Every job has a time limit** (`timeout-minutes`), a few times what it takes today, so a job that hangs stops instead of running for GitHub's default six hours.
- **Dependabot** (`.github/dependabot.yml`) proposes updates to the actions, the npm dependencies and the Rust crates weekly, a week after each release, the same wait that the package managers enforce, so they accept every version it proposes.
- **The Node version comes from `.node-version`**, the same file local tools read, and the Rust toolchain from `rust-toolchain.toml`.
