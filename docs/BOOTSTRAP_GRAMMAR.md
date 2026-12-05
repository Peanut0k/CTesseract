# C Tesseract bootstrap grammar

**Status:** implementation baseline for E1, deliberately smaller than the complete D1 language grammar.

This document freezes only the syntax currently accepted by the first frontend. It is not a replacement for the normative D1 language specification. Features outside this subset must produce diagnostics or remain unimplemented; they must not be approximated with silently different semantics.

## Source structure

A source file may contain one optional module declaration, zero or more imports, and function declarations:

\`\`\`ct
module demo.app
import demo.math as math
import demo.collections.*

fn main() -> i32 {
    let answer: i32 = 40 + 2
    return answer
}
\`\`\`

A module path is dot-separated. An import may use an alias (as name) or a wildcard suffix (.*). The full D1 import-resolution rules are not part of this parser milestone.

## Functions

\`\`\`ct
fn add(i32 left, i32 right) -> i32 {
    return left + right
}

fn identity<T>(T value) -> T {
    value
}
\`\`\`

Parameters use type-before-name order. A return type is optional. Generic parameter names are accepted syntactically; declaration bounds, constraints, and semantic checking are later phases.

## Types in the bootstrap parser

- Named and qualified types: i32, demo.math.Vector
- Generic type applications: Vector<i32>
- Shared or mutable references: &T, &mut T

The complete type grammar also includes constructs not implemented in this bootstrap parser, including tuples, function types, arrays, optionals, and advanced generic forms.

## Statements and block values

\`\`\`ct
fn calculate() -> i32 {
    let base: i32 = 40
    let mut result: i32 = base + 2
    return result
}

fn expression_result() -> i32 {
    40 + 2
}
\`\`\`

The parser recognizes let, let mut, const, return, break, continue, nested blocks, and expression statements. A final unterminated expression before } is represented as the block tail expression.

Statements may be separated by semicolons or newlines. Newlines are retained by the lexer so later parser rules can distinguish a statement boundary from a line break inside an unfinished expression. The initial parser accepts newlines after an operator and within delimited lists; full contextual termination rules remain governed by D1 and will be expanded with tests.

## Expressions

The initial expression parser supports:

- Identifiers and integer, floating-point, string, and boolean literals
- Parenthesized expressions
- Prefix -, !, ~, and &
- Calls and member access
- *, /, %, +, -, shifts, comparisons, equality, bitwise operators, &&, ||, and ??

Binary operators use a Pratt parser with an explicit precedence table. Simple mutable variable assignment and bootstrap `if`, `else`, `while`, `loop`, `break`, and `continue` statements are implemented. Indexing, ranges, lambdas, casts, object construction, pattern matching, full generics, and advanced ownership operations are not yet implemented.

## Lexical baseline

- Identifiers accept Unicode alphabetic characters, digits after the first character, and _.
- Integer and decimal/exponent floating-point tokens are recognized; numeric validation is a later semantic step.
- Strings use double quotes and support \n, \r, \t, \0, \\, and \".
- // line comments and /* ... */ block comments are recognized.
- Newlines are emitted as tokens. Spaces, tabs, and carriage returns are skipped.
- Source spans are half-open UTF-8 byte ranges.

## Deliberately deferred

The bootstrap frontend now implements nominal struct declarations/literals/field access/mutation and basic trait/interface/impl syntax; it does not yet implement classes, full inheritance, patterns, macros, attributes, full type type syntax, complete contextual newline rules, arrays, full generics, or ownership/lifetime completeness. Control-flow statements, assignment, local semantic/type checking, TIR-H construction, and native bootstrap code generation are implemented for their documented subset. These boundaries are implementation status, not changes to the language design.
