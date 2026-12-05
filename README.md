# C Tesseract

C Tesseract is an evolving programming language and compiler project. The language design baseline is documented separately from the intentionally smaller bootstrap grammar used to bring up the first compiler.

## Compiler status

The E1 compiler foundation is being implemented in Rust.

Current frontend pipeline:

- Source files and UTF-8 byte spans
- Structured diagnostics
- Lexer with newline-preserving tokens
- Recursive-descent parser with a Pratt expression parser
- Minimal ct command-line frontend

The current frontend is a bootstrap subset, not a complete implementation of the D1 language specification. It now includes basic name/type checking and typed TIR-H construction. See the [bootstrap grammar](docs/BOOTSTRAP_GRAMMAR.md) and [compiler architecture](docs/COMPILER_ARCHITECTURE.md).

## Build

Requires a current stable Rust toolchain.

\`\`\`sh
cargo build --workspace
cargo test --workspace
cargo run -p ct -- examples/hello.ct
cargo run -p ct -- check examples/hello.ct
cargo run -p ct -- build examples/hello.ct
cargo run -p ct -- run examples/hello.ct
cargo run -p ct -- run examples/io.ct
\`\`\`

The CLI supports bootstrap parsing, semantic/type and TIR-H checks, and native Linux x86-64 executable generation for the implemented subset. Native code generation requires GCC. The LLVM backend will replace the isolated GCC lowering later.

## Runtime and standard library status

D5 bootstrap components now include:

- `runtime/core`: runtime bootstrap configuration.
- `runtime/memory`: allocation tracking foundation.
- `std/core`: `Optional` and `Result` representations.
- `std/strings`: UTF-8 byte and Unicode scalar counting.
- `std/collections`: initial `Vector` alias and constructor.
- `std/io`: Rust-side console abstractions plus native `print` and `println` lowering.

These components are bootstrap foundations, not a complete implementation of the D1 standard library.

# Developer toolchain

The D6 developer toolchain commands support:

- `new` and `init`: create `ct.toml`, `src/main.ct`, and `tests/`.
- `check`, `build`, and `run`: work with a project manifest entry or an explicit `.ct` file.
- `test`: discover and semantically verify `.ct` test sources.
- `fmt`: format bootstrap CT source files.
- `doc`: generate a minimal HTML documentation page.
- `clean`: remove the project `build/` directory.

Example usage:

\`\`\`sh
cargo run -p ct -- new MyApp
cargo run -p ct -- init
cargo run -p ct -- check
cargo run -p ct -- build
cargo run -p ct -- run
cargo run -p ct -- test
cargo run -p ct -- fmt
cargo run -p ct -- doc
cargo run -p ct -- clean
\`\`\`

## Compiler benchmarks

Run deterministic lexer, parser, and frontend pipeline baselines with:

```sh
cargo run -p ct-bench -- 100
```

The benchmark reports median elapsed time across five samples for each requested iteration count.

## C Tesseract v0.1 bootstrap release

D7 validation establishes the first native bootstrap release baseline:

- Rust workspace formatting and tests are required in CI.
- Clippy checks all workspace targets with warnings denied.
- Frontend and native executable smoke tests run from `.ct` examples.
- Conformance sources live under `tests/conformance/`.
- Negative diagnostic sources live under `tests/diagnostics/`.
- Native Linux x86-64 execution requires GCC in the current environment.

The v0.1 release implements the documented bootstrap subset. Full D1 classes, complete ownership, generics, async/concurrency, macros, GC, LLVM, JVM, .NET, GPU, stable ABI, and the complete standard library remain future milestones. See `docs/V1_AUDIT.md` for the live status matrix.

## v0.2 compiler hardening

v0.2 is in progress. Implemented hardening now includes bootstrap `if/else`, `while`, `loop`, assignment, recursive TIR block verification, dedicated condition assignment diagnostics, conformance fixtures, and compiler benchmark infrastructure. Remaining v0.2 work is incremental build validation, lexer/parser fuzz coverage, and a complete documented regression suite.

## v0.3 type-system foundations

v0.3 is in progress. The compiler now recognizes trait/interface declarations, generic `where` constraints, and trait associated-type names and impl associated-type bindings. `ct-types` provides constraint identities, structural compatibility, associated-type metadata, and conversion ranking. Basic trait implementation validation, generic type-environment substitution, and associated binding resolution are also implemented. Nominal struct declarations, struct literals, field access/mutation, C layout generation, partial move tracking, borrow conflict checks, Shared/Weak counters, and constructor/destructor TIR metadata are now implemented. Full associated-type resolution, generic associated types, trait defaults, overload specialization, and structural adaptation remain future work.

## Basic usability backfill

The bootstrap compiler now supports mixed `print`/`println` arguments, compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`), C-style `for` loops, and primitive `String(...)` conversion. These features are implemented as bootstrap constructs and remain subject to the documented diagnostics and limitations.

## v0.5 concurrency foundations

v0.5 has reserved syntax and runtime capability foundations for async/await, threads/tasks, Send/Sync, atomics, mutexes, channels, and synchronization. State-machine lowering, scheduler execution, and unsafe-free concurrent native lowering remain unimplemented.

## v0.6-v0.8 foundations

v0.6 reserves compile-time, macro, and reflection constructs with explicit unsupported diagnostics and capability-controlled compile-time environment models. v0.7 adds filesystem/network capability scaffolds. v0.8 adds LSP, package, and debugger capability stubs. Full implementations remain future milestones.

## v0.9 core backlog

Array and indexing, fixed array literals, `Vector<T>`, enum payload declarations, and bootstrap match lowering are implemented in the native subset. Guarded arms, binding patterns, Optional/Result postfix `?`, full collections, LLVM, ABI conformance, and target expansion remain ahead; unsupported constructs must diagnose rather than silently approximate.
