---
"@claas.dev/guidelines": patch
---

The Rust guideline names `let_underscore_must_use`, which the shared lints now turn on: an error thrown away with `let _ =` needs an exception with a reason, like one dropped with `.ok()`.
