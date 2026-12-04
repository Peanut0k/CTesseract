# C Tesseract D7 Validation and v0.1 Release Baseline

## Release acceptance

A v0.1 bootstrap release requires:

- Rust workspace formatting and tests pass.
- The frontend parses and semantically checks the bootstrap grammar.
- Invalid source produces source-mapped diagnostics.
- Native Linux x86-64 executables build for supported bootstrap programs.
- `check`, `build`, `run`, `test`, `fmt`, `doc`, `new`, `init`, and `clean` operate on the documented project layout.
- Implemented behavior is distinguished from deferred D1 features.

## Scope

The v0.1 release is a bootstrap compiler, not complete D1 or D2 feature coverage. Advanced classes, full ownership, generics, async, macros, GC, LLVM, JVM, .NET, and GPU targets remain outside the v0.1 acceptance scope.
