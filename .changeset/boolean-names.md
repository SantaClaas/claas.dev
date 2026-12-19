---
"@claas.dev/oxlint-plugin": minor
"@claas.dev/configuration": minor
---

Add the rule `boolean-starts-with-auxiliary-verb`: a boolean's name starts with `is`, `has` or `can`, as a question. It goes by what the code writes down: a `boolean` annotation, a type guard, or a value that can only be a boolean, such as a comparison or `!`. A function named for what it does (`runCommand`) may still return whether it worked. The configuration turns it on, so code that names a boolean otherwise now fails the lint.
