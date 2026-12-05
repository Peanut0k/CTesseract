# C Tesseract: Agent Continuation Handoff

**Repository:** C Tesseract
**Current branch:** `main`
**Current release direction:** v0.5/roadmap through v0.8 foundations
**Current validated implementation:** associated-type binding validation
**Implementation language:** Rust stable
**Native backend:** GCC lowering to C for the Linux x86-64 bootstrap target
**Authoritative design documents:**
- `docs/LANGUAGE_RULEBOOK.MD`
- `docs/BOOTSTRAP_GRAMMAR.md`
- `docs/COMPILER_ARCHITECTURE.md`
- D1/D2 specifications attached to project history

## 1. Purpose

This repository contains a working bootstrap compiler, not a complete implementation of C Tesseract.

The goal of the next agent is to continue implementation according to the language rulebook and roadmap, not to redefine language semantics. When D1 design and current implementation differ, D1 is authoritative and the implementation must be diagnosed or amended through tests.

Do not claim full support for features that are only described in the rulebook.

## 2. Current milestone status

### v0.1

Implemented:

- Source files and UTF-8 byte spans.
- Structured diagnostics.
- Handwritten lexer.
- Recursive-descent/parser Pratt-expression bootstrap parser.
- Basic semantic/type checking.
- Typed TIR-H representation.
- Native Linux x86-64 executable generation through GCC lowering.
- `println` and basic integer/string formatting.
- Basic runtime and standard-library crates.
- `check`, `build`, `run`, `test`, `fmt`, `doc`, `new`, `init`, and `clean` CLI commands.
- Conformance and integration test infrastructure.

### v0.2

Implemented:

- `if/else`, `while`, `loop`, `break`, `continue`.
- Simple mutable assignment.
- Recursive TIR verification for nested blocks and control-flow branches.
- Source cache with content fingerprints.
- Deterministic parser stress tests.
- Compiler benchmark command.
- Dedicated `CT3013` diagnostic for assignment in conditions.

Remaining v0.2 work:

- True incremental rebuild integration using source fingerprints and task/cache state.
- Larger parser fuzzer with random grammar-shaped inputs.
- More complete parser error recovery.
- Expanded regression suite for every confirmed compiler bug.

### v0.3

Implemented foundations:

- `trait` declarations.
- `interface` declarations.
- `where` generic constraints.
- Associated-type names in trait declarations.
- `Constraint` type identities.
- `AssociatedType`, `TraitModel`, `InterfaceModel`, and `StructuralType` models.
- Conversion priority ranking.
- Structural field compatibility checks.
- Semantic validation for undeclared generic parameters and unknown constraints.

Not implemented:

- Full generic constraints and inference.
- Trait implementation resolution.
- Interface dynamic dispatch.
- Associated-type resolution and equality (basic binding resolution implemented).
- Generic associated types.
- Trait defaults and GATs.
- Variadic generics.
- Full conversion ranking.
- Monomorphization/shared-generic backend behavior.
- Struct/generic overload integration.

## 3. Implemented language subset

The following constructs are supported in the bootstrap compiler:

### Variables

```ct
let health = 100;
let mut score = 0;
const MAX_HEALTH: i32 = 100;
score = score + 10;
```

### Functions

```ct
fn add(i32 a, i32 b) -> i32 {
    return a + b;
}

fn identity<T>(T value) -> T {
    return value;
}
```

The type-before-name parameter style is preferred.

### Control flow

```ct
if health > 0 {
    println("Alive");
} else {
    println("Dead");
}

while i < 10 {
    i = i + 1;
}

loop {
    i = i + 1;
    if i == 10 {
        break;
    }
}
```

### Expressions

Supported operators include:

- Arithmetic: `+`, `-`, `*`, `/`, `%`
- Comparison: `==`, `!=`, `<`, `>`, `<=`, `>=`
- Logical: `&&`, `||`
- Bitwise: `&`, `|`, `^`, `~`, `<<`, `>>`
- Assignment: `=`
- Coalesce: `??`

Assignment and short-circuit operators have bootstrap restrictions.

### Traits and interfaces

```ct
trait Numeric {}
interface Serializable {}

fn add<T>(T a, T b) -> T where T: Numeric {
    return a;
}
```

Current semantics are conservative: declarations and constraint names are recorded and validated, but full trait implementation and interface dispatch are not implemented.

### Native IO

```ct
println("Hello");
println(42);
println(true);
```

### Types currently recognized

- `i8`, `i16`, `i32`, `i64`, `i128`
- `u8`, `u16`, `u32`, `u64`, `u128`
- `f32`, `f64`
- `bool`
- `char`
- `String`
- `void`, `never`
- References: `&T`, `&mut T`

## 4. Important unsupported features

Do not silently approximate these features:

- Structs and classes.
- Full inheritance and methods.
- Properties and destructors.
- Arrays and collections beyond crate-level prototypes.
- Tuples and destructuring.
- Full for-loop forms.
- Match expressions and patterns.
- Optional and Result propagation syntax.
- Exception/try/catch lowering.
- Full ownership, borrowing and lifetimes.
- Shared/weak ownership and GC.
- Partial moves and destruction cleanup.
- Full generics, trait implementation, overload resolution and monomorphization.
- Associated-type resolution and GATs.
- Structural adaptation and dynamic dispatch.
- Lambda and closure lowering.
- Async, threads, atomics and channels.
- Macros and compile-time reflection.
- LLVM native backend.
- ARM64, RISC-V, WASM, JVM, .NET and GPU targets.
- Full package registry and dependency management.
- LSP and IntelliJ plugin implementation.

Unsupported constructs must produce diagnostics or remain unimplemented. They must not silently change language semantics.

## 5. Repository structure

```text
compiler/
  ct-source/
  ct-diagnostics/
  ct-lexer/
  ct-parser/
  ct-types/
  ct-semantics/
  ct-ownership/
  ct-tir/
  ct-codegen/
  ct-cli/
  ct-build/

runtime/
  core/
  memory/

std/
  core/
  strings/
  collections/
  io/

tools/
  ct-bench/
  ct-fmt/
  ct-test/
  ct-doc/

tests/
  conformance/
  diagnostics/

fuzz/
  targets/

examples/
 docs/
 specs/
```

## 6. Dependency direction

The intended dependency direction is:

```text
ct-cli
  -> ct-build
  -> ct-semantics
  -> ct-parser
  -> ct-lexer
  -> ct-types
  -> ct-tir
  -> ct-codegen

ct-diagnostics and ct-source sit below stages as shared primitives.
```

No backend should parse source or reimplement type/semantic authority.

## 7. Main compiler pipeline

```text
.ct source
  -> source manager/cache
  -> lexer
  -> parser/AST
  -> module/name/type/constraint resolution
  -> ownership/bootstrap checks
  -> TIR-H
  -> TIR-M lowering
  -> native/bootstrap lowering
  -> GCC C compilation
  -> ELF executable
```

## 8. Stable compiler identities

Use typed IDs and arena-backed storage rather than nested Rust references for long-lived compiler entities.

Relevant types:

- `ModuleId`
- `FunctionId`
- `TypeId`
- `GenericId`
- `BlockId`
- `ValueId`
- `PlaceId`
- `ScopeId`
- `SourceId`
- `InstanceId`

Source offsets are UTF-8 byte offsets. Diagnostics translate offsets into source line/column values.

## 9. Build and validation commands

```sh
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

cargo run -p ct -- check examples/hello.ct
cargo run -p ct -- run examples/hello.ct
cargo run -p ct -- build examples/meow.ct
cargo run -p ct -- test tests/conformance
cargo run -p ct-bench -- 100
```

Project commands:

```text
ct new
ct init
ct build
ct run
ct check
ct test
ct fmt
ct doc
ct clean
```

## 10. Known implementation constraints

The native backend is currently a GCC C lowering, not LLVM.

Known bootstrap limitations:

- Integer overflow is not fully lowered as a safe checked-arithmetic runtime failure.
- Native object representation is not the normative final ABI.
- Ownership checking now includes partial field moves, immutable/mutable borrow conflict checks, and Shared/Weak strong/weak count foundations.
- Generic constraints are syntax/semantic validation foundations, not specialization.
- Trait/interface declarations do not implement dispatch or requirements.
- Associated types are recorded syntactically but not resolved by type identities.
- Array types and postfix indexing syntax are implemented as bootstrap foundations.
- Nominal struct declarations, struct literals, field access and mutation, C layout generation, and field diagnostics are implemented; methods and inheritance remain ahead.
- C-style for-loops are implemented; collection for-loops remain unsupported.
- Enum declarations, payload variants, literal/wildcard/binding match patterns and guarded match lowering are bootstrap foundations; enum payload binding extraction and final ABI lowering remain incomplete.
- Optional/Result types and postfix `?` type recognition are bootstrap foundations; native propagation lowering remains unsupported.
- Incremental compilation is not fully integrated.

## 11. Next implementation order

The next agent should continue v0.3 and v0.4 in this order:

### v0.3 completion

1. Resolve trait implementations against concrete types.
2. Resolve associated types from trait implementations.
3. Reject duplicate associated types and ambiguous associated-type equality.
4. Implement generic substitution through `TypeEnvironment`.
5. Implement overload candidate ranking using `ConversionPriority`.
6. Add explicit structural adaptation diagnostics.
7. Expand `where` parser syntax for multiple constraints and interfaces.

### v0.4 ownership and objects

1. Complete nominal struct parsing.
2. Implement struct construction and field access.
3. Add class/basic methods and single inheritance.
4. Implement partial moves.
5. Complete borrow/lifetime flow analysis.
6. Implement `Shared<T>` and `Weak<T>` runtime semantics.
7. Implement deterministic destructor lowering.
8. Add GC types only after root/write-barrier architecture is tested.

### v0.5 concurrency

1. Add threads and task primitives.
2. Implement `Send`/`Sync` validation.
3. Implement async state lowering.
4. Add atomics and synchronization primitives.

### v1.0 hardening

1. Replace GCC lowering with LLVM while preserving TIR semantics.
2. Complete conformance suite.
3. Add incremental compilation and cache identity.
4. Add fuzzing to CI.
5. Stabilize ABI and diagnostics.

## 12. Git workflow

Manage Git directly:

- Keep `main` synchronized.
- Commit one coherent milestone at a time.
- Run formatting, tests, lint, and examples before committing.
- Do not commit generated executables or C sidecars.
- Remove `examples/*.ct.c` and executable outputs before committing.
- Push after each validated milestone.

A v0.3 commit should be separate from v0.2 and v0.4 changes.

## 13. Rules for future agents

1. Do not redefine D1 semantics in the compiler implementation.
2. Do not silently accept unsupported constructs.
3. Every implemented feature needs positive and negative tests.
4. Every confirmed bug needs a regression test.
5. TIR and codegen must only be reached after semantic validation.
6. Backend limitations must be diagnosed.
7. Update rulebook status and this handoff when implementation status changes.
8. Preserve the bootstrap subset while expanding it.
9. Commit and push validated milestone slices.
10. Keep this handoff synchronized with the actual repository.

## 14. Handoff status summary

Current state:

- v0.1: bootstrap release foundation implemented.
- v0.2: hardening implemented and in progress.
- v0.3: foundational type-system models implemented; full type-system completion remains.
- v0.4 nominal structs and basic ownership implemented; v0.5-v0.8 foundations implemented, full runtime/ecosystem implementations remain ahead.

The project is past planning and has a working native bootstrap compiler, but it is still substantially below the complete D1 language specification and the v1.0 target.

## Basic usability status

Mixed print arguments, compound assignment, C-style for loops, and primitive String conversion are implemented in the bootstrap compiler.

## v0.5 status

Async/await are reserved and diagnosed until state-machine lowering exists. Task state and Send/Sync capability structures are scaffolded. Threads, atomics, channels, mutexes, and synchronization primitives are not native-runtime complete.

## v0.6-v0.8 status

v0.6 foundation: explicit diagnostics and capability models. v0.7 foundation: filesystem/network capability crates. v0.8 foundation: LSP/package/debugger status scaffolds. Full macros, reflection, networking, package registry, LSP transport, and debugger adapters remain unimplemented.


## 15. Implementation Status Matrix

| Area | Current status | Evidence |
|---|---|---|
| Lexer/parser | Bootstrap implemented | Handwritten lexer, recursive parser, Pratt expressions, control flow, structs, traits/interfaces/impl, C-style for |
| Type system | Foundations implemented | Primitive types, inference, constraints, associated-type models, structural compatibility |
| Ownership | Partial | Whole/field moves, immutable/mutable borrow conflict checks, Shared/Weak counters |
| Structs | Bootstrap implemented | Declaration, literal construction, field access/mutation, C layout |
| Async/concurrency | Reserved/foundation | Async/await diagnostics, task capability models, Send/Sync scaffolds |
| Compile-time/macros/reflection | Reserved/foundation | Explicit unsupported diagnostics and capability environment |
| Standard library | Partial/prototype | Core, strings, collections, io, filesystem/network capability scaffolds |
| Developer ecosystem | Stubs/foundation | CLI, fmt/test/doc/bench; LSP/package/debugger capability stubs |
| LLVM/backend targets | Not implemented | GCC C lowering only |
| Full v1.0 conformance | Not implemented | No complete specification-conformance suite |
