# 0006 Guidelines copied into each project, skills through a plugin

**Status:** Proposed.

## Context

The guidelines are mainly for agents (the author, 2026-12-19). Claude Code loads a rule from `.claude/rules/` when it reads, writes or edits a file that the rule's `paths` match. Other agents read `.agents/rules/`. Neither can extend a file from a package.

Claude Code's [plugins](https://code.claude.com/docs/en/plugins-reference) can bring skills, hooks, agents and commands to every session in a project that enables them, pinned to a commit. They can't bring rules: there's no rules folder in a plugin, and a `CLAUDE.md` in one isn't loaded. A symbolic link in `.claude/rules/` to a file outside the project needs approval before its rules load.

## Decision

- **`sync` copies the guidelines into each project**, into `docs/guidelines/`, `.claude/rules/` and `.agents/rules/`, with a header that says where to edit them. `sync --check` fails in CI when a copy is out of date or was edited by hand. It reads a settings file from the first release, so options added later have a place to go.
- **The shared text uses neutral examples and names no project.** A project adds its own examples and rules in an "In this project" file per topic, which `sync` never touches (the author, 2026-12-19).
- **This repository is also a Claude Code plugin marketplace** for skills: going through findings, writing a decision record, running `sync`. A project enables it in `.claude/settings.json`.
- **The website publishes the same guidelines** as plain Markdown, one version per release (see [0003](0003-astro.md)), for agents and people outside the projects.

## Alternatives

- **Only the website**, with agents fetching the guidelines. Rejected: rules load by path only from files in the project, and a cloud session may not be allowed to reach the site.
- **Guidelines as skills in the plugin.** A skill can name `paths` too, but whether it loads as reliably as a rule is untried, and it wouldn't reach agents other than Claude Code. To be tried before anything depends on it.
- **Symbolic links into `node_modules`.** They point outside the project, so each needs approval, and they break until the project's dependencies are installed.

## Consequences

- **Updating a project's guidelines is a pull request**: Dependabot bumps `@claas.dev/guidelines`, and `sync` updates the copies in the same pull request.
- **A project's guideline files are partly generated**, and a hand edit to one fails CI, so the edit goes upstream or into the project's own file.
