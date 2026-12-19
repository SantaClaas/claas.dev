# @claas.dev/oxlint-plugin

Lint rules for naming, branching and error handling, as an [oxlint](https://oxc.rs/docs/guide/usage/linter) JavaScript plugin. Each rule's reason is in the guideline it links to, in `docs/guidelines/`.

```jsonc
// .oxlintrc.json
{
  "jsPlugins": ["@claas.dev/oxlint-plugin"],
  "rules": {
    "claas.dev/no-else": "error",
  },
}
```

| Rule | What it reports |
| --- | --- |
| `blank-line-after-scope` | A statement right after one that opens a scope (`if`, a loop, `try`, `switch`), without a blank line; the fix adds it |
| `boolean-starts-with-auxiliary-verb` | A boolean, or a function that returns one, whose name doesn't start with `is`, `has` or `can`. Without it, `if (open)` could test a truthy value, an action or a thing; `if (isOpen)` is a question |
| `function-starts-with-verb` | A function whose name doesn't start with a verb |
| `no-else` | Every `else` |
| `no-intermediate-array` | `map`, `filter` or `flatMap` building an array the next step throws away, where iterator helpers would do |
| `no-kind` | Every name `kind` the code declares |
| `no-repeated-name` | A property that repeats its type's name, or is read from a variable of the same name |
| `no-shared-noun` | Three or more exported functions, or methods of one type, whose names share the noun after the verb |
| `no-shared-prefix` | Properties of one type whose names start with the same word |
| `one-operation-per-try` | A `try` block with more than one statement, or one that branches or loops |
| `prefer-using` | Every `finally`, where `using` or a `DisposableStack` would clean up |
| `require-reason` | A comment that turns a rule off without a reason after `--` |
| `shorter-branch-first` | An `if` that ends the scope and is longer than the code after it |

## License

Apache 2.0, in [`LICENSE`](../../LICENSE) at the root of the repository, which pnpm packs into the package.
