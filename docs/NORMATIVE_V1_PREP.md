# Normative C Tesseract v1.0 Preparation Plan

## Purpose

This document separates **bootstrap v1 readiness** from **normative v1.0 completion**. It is executable roadmap material for replacing GCC/C, stabilizing ABI semantics, and completing release conformance.

## Current Baseline

- `ct` is a working bootstrap compiler.
- GCC lowering to C is the Linux native backend.
- LLVM IR text scaffolding exists; native LLVM lowering and verification are incomplete.
- Primitive ABI layout metadata exists; aggregate layouts remain unstable and no normative ABI freeze exists.
- Async, complete ownership, complete generics/traits, full collections, collection iteration, and complete conformance remain incomplete.
- `ct release-check` is the bootstrap release gate; it is not normative v1.0 certification.

## Required v1.0 Workstreams

### 1. LLVM native backend

Create an isolated backend crate with this pipeline:

```text
TirProgram -> LLVM IR plan -> LLVM module -> object code -> linker -> executable
```

Requirements:

- TIR remains backend-independent.
- GCC/C lowering becomes an explicitly documented bootstrap fallback.
- LLVM lowering must cover every feature accepted for normative v1.0.
- Unsupported features must diagnose with a stable diagnostic code.
- Linux x86-64 is the first target; ARM64 and RISC-V require target conformance.
- Add LLVM module verification and native smoke tests.

### 2. Stable ABI freeze

Freeze a versioned ABI for:

- Primitive integer, floating-point and bool representations.
- String and character layouts.
- Array and vector representations.
- Struct layout and field offsets.
- Enum discriminants and payload layouts.
- Optional and Result representations.
- Shared/Weak ownership representations.
- Task and future representations.
- Foreign-function and exception boundaries.
- Calling convention and unwinding behavior.

No ABI field may change within v1.0. ABI-breaking changes require a major version.

### 3. Frontend and type-system completion

- Complete generic substitution and monomorphization.
- Complete trait implementation, overload and associated-type resolution.
- Complete structural adaptation and dynamic dispatch.
- Complete local, reference, move and lifetime analysis.
- Complete Shared/Weak, destructor and GC root semantics.
- Complete exception/defer lowering and propagation.

### 4. Async and concurrency completion

- Implement async state-machine lowering.
- Implement task scheduling and migration.
- Implement Send/Sync verification.
- Implement atomics, mutexes and channels.
- Reject invalid cross-thread captures before codegen.
- Verify async and concurrency behavior with positive and negative conformance tests.

### 5. Collection completion

- Implement native fixed arrays and dynamic vectors.
- Implement bounds semantics and `.get` Optional behavior.
- Implement collection iteration.
- Implement the specified collection family or diagnose unsupported collection types.
- Add allocator and ownership integration.

### 6. Conformance and quality gate

Required release commands:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p ct -- test tests/conformance
cargo run -p ct -- release-check
```

Release candidates must additionally include:

- Positive and negative conformance fixtures for every normative v1.0 construct.
- Lexer/parser fuzzing.
- Semantic and codegen differential tests.
- Native ABI layout tests.
- Incremental cache invalidation tests.
- Reproducible release-build verification.

## ABI Freeze Definition of Done

- ABI document and machine-readable layout metadata are committed.
- TIR ABI metadata reports `stable: true` only after layouts are frozen.
- C/GCC bootstrap ABI is separated from normative ABI.
- Cross-target size, alignment and representation tests pass.
- Diagnostic codes and messages relevant to ABI failure are stable.

## LLVM Definition of Done

- LLVM is a workspace dependency or isolated optional backend.
- The GCC backend is selected only for an explicit bootstrap fallback.
- LLVM module verification passes for release fixtures.
- LLVM lowering preserves TIR semantics or produces a diagnostic.
- Linux x86-64 native smoke tests pass.
- Cross-target behavior is documented and conformance-tested.

## Recommended Commit Order

1. Add normative v1 preparation checklist and ABI freeze template.
2. Add backend capability and diagnostic interfaces.
3. Implement first LLVM lowering for arithmetic/control flow.
4. Add stable ABI layout tests.
5. Expand async, ownership, collections and conformance.
6. Make LLVM the release backend and isolate GCC as bootstrap fallback.
7. Run a clean normative v1 audit and update release status.

## Release Status Rule

Documentation must continue to say **NOT READY FOR normative v1.0** until all implementation gates in this plan are complete. The bootstrap v1 gate must remain identified as a bootstrap subset, not as normative v1.0 certification.
