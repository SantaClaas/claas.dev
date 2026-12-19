---
"@claas.dev/configuration": minor
---

Ban `Date` in favour of Temporal: `no-restricted-globals` reports `new Date()` and `Date.now()`, and `typescript/no-restricted-types` reports `Date` as a type. Code that still uses `Date` now fails the lint.
