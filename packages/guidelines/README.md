# @claas.dev/guidelines

The coding guidelines and tool settings my projects share, and `claas-dev-guidelines sync`, which copies them into a project where people read them, coding agents load them and the tools find them.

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

## Settings files

Name the shared settings files the project takes under `files` in `guidelines.json`. So far that's `clippy.toml`:

```json
{ "topics": { "rust": {} }, "files": { "clippy.toml": {} } }
```

`sync` writes the whole file at the project's root, since Clippy can't include another file: a note on where to change it, the shared settings, and the project's own from `clippy.in-this-project.toml` beside it. A project setting that replaces a shared one needs a reason in `guidelines.json`; `sync` then leaves the shared one out, and fails without the reason, or on a reason for a setting the project doesn't replace:

```json
{
  "files": {
    "clippy.toml": {
      "replaced": { "disallowed-names": { "reason": "The parser names its token type kind." } }
    }
  }
}
```

## The project's own additions

A project's examples and rules for a topic go in `docs/guidelines/<topic>.in-this-project.md`, beside the copy, so its links work the same. `sync` never writes that file: it appends it to the copy under "In this project", so agents load both together. Write it without a title, with headings from `###`.

A topic with no shared counterpart, such as one for the project's framework, stays a file of the project's own in `docs/guidelines/`, which `sync` doesn't touch.

## Updating

Dependabot proposes a new version of the package; run `sync` in the same pull request, so the copies change with it, and `--check` passes.
