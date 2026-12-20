# @claas.dev/guidelines

The coding guidelines my projects share, and `claas-dev-guidelines sync`, which copies them into a project where people read them and coding agents load them.

The topics so far:

| Topic | Applies to |
| --- | --- |
| [`principles`](guidelines/principles.md) | all code, always |
| [`rust`](guidelines/rust.md) | Rust files and the Cargo settings |
| [`workflows`](guidelines/workflows.md) | `.github/` |

## Using it

```bash
pnpm add --save-dev --save-exact @claas.dev/guidelines
```

Name the topics the project takes in `guidelines.json` at its root, and change a topic's `paths` where the project's files live elsewhere:

```json
{
  "topics": {
    "principles": {},
    "rust": { "paths": ["**/*.rs", "**/Cargo.toml", "server/**"] }
  }
}
```

Then copy them, and check the copies in CI:

```bash
pnpm exec claas-dev-guidelines sync
```

```bash
pnpm exec claas-dev-guidelines sync --check
```

For each topic, `sync` writes:

- **`docs/guidelines/<topic>.md`:** the shared text, with the topic's `paths` as front matter (none for a topic that always applies) and a note on where to change it.
- **`.claude/rules/<topic>.md`:** a link to that file, which Claude Code loads when it works on a file the `paths` match.
- **`.agents/rules/<topic>.md`:** a rule that points other agents at the same file, by the same paths.

`--check` writes nothing, and fails when one of them is missing, out of date or was edited by hand. A hand edit belongs upstream, in this package, or in the project's own additions.

## The project's own additions

A project's examples and rules for a topic go in `docs/guidelines/<topic>.in-this-project.md`, beside the copy, so its links work the same. `sync` never writes that file: it appends it to the copy under "In this project", so agents load both together. Write it without a title, with headings from `###`.

A topic with no shared counterpart, such as one for the project's framework, stays a file of the project's own in `docs/guidelines/`, which `sync` doesn't touch.

## Updating

Dependabot proposes a new version of the package; run `sync` in the same pull request, so the copies change with it, and `--check` passes.
