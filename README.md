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

The current parser is a bootstrap subset, not a complete implementation of the D1 language specification. See the [bootstrap grammar](docs/BOOTSTRAP_GRAMMAR.md) and [compiler architecture](docs/COMPILER_ARCHITECTURE.md).

## Build

Requires a current stable Rust toolchain.

\`\`\`sh
cargo build --workspace
cargo test --workspace
cargo run -p ct -- examples/hello.ct
\`\`\`

The CLI currently parses source files. It does not yet type-check, generate machine code, or execute programs.
