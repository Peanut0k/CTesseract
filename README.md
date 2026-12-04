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
