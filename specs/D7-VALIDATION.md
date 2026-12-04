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

## v0.2 Compiler Hardening Acceptance

v0.2 requires:

- Stable control-flow parsing and native lowering for `if/else`, `while`, `loop`, `break`, and `continue`.
- Recursive TIR verification for nested blocks and control-flow branches.
- Dedicated diagnostics for invalid condition assignment and mutability violations.
- Positive and negative conformance fixtures for control flow.
- Deterministic lexer/parser benchmark baselines.
- Reproducible workspace and integration tests.
