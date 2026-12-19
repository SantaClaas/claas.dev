# 0001 One repository for everything the author shares

**Status:** Proposed.

## Context

The author's projects ([week-budget-planner](https://github.com/SantaClaas/week-budget-planner), [ebe](https://github.com/SantaClaas/ebe), [bunny-and-slyde](https://github.com/SantaClaas/bunny-and-slyde)) share lint rules, checks, settings, guidelines for people and agents, and some runtime code, such as the typed broadcast channel in [flashcut](https://github.com/SantaClaas/flashcut), week-budget-planner and bunny-and-slyde. That one started in [meal](https://github.com/SantaClaas/meal) (`app/src/broadcast.ts`, from 2025-12-08), as typed messages over one channel with a Solid hook to listen (the author, 2026-12-19). Each project holds a copy, and the copies have drifted apart. The author wants to improve them in one place and have every project pick the change up (the author, 2026-12-19). The why and the measured drift are in week-budget-planner's [0008](https://github.com/SantaClaas/week-budget-planner/blob/main/docs/decisions/0008-shared-standards.md).

The author also wants the guidelines on the website, where agents can read them, since that's mainly who they're for (the author, 2026-12-19).

## Decision

This repository becomes the author's own monorepo: one pnpm workspace that holds the website and everything the author shares between projects (the author, 2026-12-19). The repository, the npm scope (`@claas.dev`) and the domain share one name.

- **Each shared piece is a package of its own** in the workspace, with its own version, so a project takes only what it needs.
- **The website reads the guidelines from the same files** that the packages ship, so the two can't disagree.

## Alternatives

- **A repository of its own for the shared code**, such as `standards`. It would keep the website's dependency updates apart from the packages', but then the guidelines would live in two repositories (the author, 2026-12-19).
- **GitHub's `.github` repository.** It's the name GitHub gives an account's defaults, but it only covers what GitHub reads (issue and pull request templates), not packages or a site.
- **A repository per package.** Not recorded whether it was weighed.

## Consequences

- **The repository is public**, since its packages are on npm and other repositories call its workflows.
- **Dependabot's updates for the site and for the packages arrive in one repository.**
- **Code that leaves a project for this one** is adapted to work without that project: no paths, names or examples of the project in it.
