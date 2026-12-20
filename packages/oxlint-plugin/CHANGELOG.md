# @claas.dev/oxlint-plugin

## 0.2.1

### Patch Changes

- 07509c4: Accept "jump" and "play" as verbs that start a function name, for bunny-and-slyde's `jumpTo` and `playBeats`.

## 0.2.0

### Minor Changes

- 6fb5cc8: Add the rule `boolean-starts-with-auxiliary-verb`: a boolean's name starts with `is`, `has` or `can`, as a question. It goes by what the code writes down: a `boolean` annotation, a type guard, or a value that can only be a boolean, such as a comparison or `!`. A function named for what it does (`runCommand`) may still return whether it worked. The configuration turns it on, so code that names a boolean otherwise now fails the lint.

## 0.1.0

### Minor Changes

- ab7710b: First release.
