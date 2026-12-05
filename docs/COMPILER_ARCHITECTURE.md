# Compiler architecture

## Initial frontend crates

The E1 workspace is split into small crates with one-way dependencies:

- ct-source: file identities, source text, and UTF-8 byte spans.
- ct-diagnostics: structured diagnostics and source-location rendering.
- ct-lexer: source text to tokens, retaining newline tokens.
- ct-parser: recursive-descent declarations/statements and Pratt expressions.
- ct: command-line driver for the frontend.

The dependency direction is intentional. Source and diagnostics do not depend on the parser, and the parser does not depend on code generation.

## Source and span model

Every source file receives a session-local FileId. A Span is a half-open range of UTF-8 byte offsets within that file. This keeps slicing exact and avoids storing references into growable compiler-owned buffers. User-facing columns are calculated from the source text and count Unicode scalar values.

## Frontend pipeline

\`\`\`text
source text
    -> lexer
    -> tokens + lexical diagnostics
    -> parser
    -> AST + syntax diagnostics
\`\`\`

The parser recovers at statement and top-level boundaries to report more than one syntax error in a run. AST nodes own their data; they do not borrow from the source buffer.

## Planned next layers

The next implementation stages add name resolution, type representation/checking, ownership analysis, typed IR, lowering, optimization, and an isolated LLVM backend. LLVM must not become a dependency of source handling, lexing, parsing, or type checking. The custom Tesseract IR remains the compiler's central representation.

## Backend replacement preparation

Backend behavior is isolated behind codegen/TIR boundaries:

- GCC/C lowering is the current bootstrap native backend.
- `BackendKind::GccC` and `AbiMetadata { stable: false }` identify bootstrap-only output.
- LLVM must consume TIR and emit independent target output.
- LLVM implementation must not alter lexer, parser or semantic crates.
- GCC remains an explicit fallback only after LLVM and stable ABI verification are complete.

Normative ABI and LLVM release gates are tracked in `docs/NORMATIVE_V1_PREP.md`.

## Safety and quality rules

- Rust unsafe code is forbidden at workspace level unless a narrowly reviewed future decision changes that rule.
- Every crate has focused unit tests; cross-crate behavior belongs in integration or conformance tests.
- Language semantics are specified by D1. Bootstrap omissions are tracked as implementation gaps rather than alternate language rules.
