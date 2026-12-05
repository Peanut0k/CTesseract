# C Tesseract Programming Language Specification

**Consolidated design specification, Version 1.0**
**Date:** 5 December 2026
**Name:** C Tesseract  |  **Short name:** CT  |  **Extension:** `.ct`

> This companion is a concise export of the full DOCX structure. The DOCX is the formatted master document.

C TESSERACT

Programming Language Specification

Consolidated Design Specification
Version 1.0 • 5 December 2026
Language name: C Tesseract  |  Short name: CT  |  Source extension: .ct

Working specification compiled from the accepted project decisions.
Normative intent is distinguished from implementation status.

## Document status and how to read this specification

This document consolidates the C Tesseract language and compiler design decisions established during the project. It is intended to be the single working reference for the language's goals, syntax, semantics, memory model, runtime, compiler architecture, build ecosystem, IDE integration and conformance strategy.

Status: D1 design decisions are resolved through D1-A to D1-G and a cross-section consistency audit. This does not mean that a parser, compiler, runtime, backend, package manager or conformance suite has been implemented. The specification is a design baseline, not a claim of implementation or standardization.

Use the following status vocabulary consistently:

Normative rules define required language behavior. Informative material explains motivation or examples. Implementation-defined behavior is selected by a compiler/runtime within stated constraints and must be documented. Unsupported target behavior must be diagnosed rather than silently approximated.

## 1. Identity, goals and philosophy

C Tesseract (CT) is a general-purpose, multiparadigm, statically and strongly typed programming language with type inference. Its design combines approachable Java/C#-inspired syntax with explicit ownership, borrowing, optional garbage collection, compile-time programming, concurrency and multiple compilation targets.

The project aims to produce a coherent language, implementable specification, compiler, standard library, tooling, benchmarks and real-world applications. Feature integration and implementation feasibility take priority over feature count.

Native ahead-of-time compilation is the primary execution model. The architecture may support JIT compilation without requiring a VM.

A standalone native executable must not require a mandatory virtual machine.

The compiler has a shared frontend and language-owned intermediate representation, with multiple backends.

The language is organized around four dimensions: Control, Abstraction, Safety and Computation.

Safe code is the default; unsafe operations require explicit unsafe contexts.

The language is designed for native CPU, WebAssembly, JVM, .NET and GPU targets, subject to target capability restrictions.

The official developer experience targets IntelliJ IDEA, with a separate Language Server Protocol implementation for other editors.

### 1.1 Foundational requirements

## 2. Lexical structure and source conventions

### 2.1 Source text

Source files use UTF-8.

Identifiers may use Unicode characters; keywords and operators are ASCII.

The language is case-sensitive.

Line comments use //; block comments use /* ... */; documentation comments use /** ... */.

Blocks require braces. Indentation is stylistic and controlled by the formatter.

Semicolons are optional when line breaks make statement boundaries unambiguous. Semicolons may separate multiple statements on one line.

Newlines are retained as parser metadata; newline is not an unconditional statement terminator.

### 2.2 Reserved keyword baseline

The initial reserved keyword set is:

```ct
module import export type struct class interface trait fn return async await yield\nlet mut const static if else match for while loop break continue unsafe move\nref weak gc true false null void never try catch throw Result Optional where\nas is in this super new defer comptime parallel synchronized
```

The keyword list is a reserved-word baseline. The word `new` remains reserved even though ordinary construction syntax does not require it. Exact contextual-keyword treatment must be reflected in the final lexer/grammar appendix.

### 2.3 Operators and punctuation

The accepted operator families include arithmetic, comparison, logical, bitwise, shifts, assignment and compound assignment, `->`, `=>`, `?.`, `??`, `..`, `...`, `::`, and postfix `?`. `=>` is a lambda or match-arm delimiter, not a general binary operator.

### 2.4 Naming and style

Types use PascalCase.

Methods and functions use camelCase.

The official formatter is `ct fmt`.

Default formatting uses four spaces and a 100-character line width.

Formatting must be idempotent and semantics-preserving.

## 3. Syntax and language constructs

### 3.1 Functions and parameters

Standalone functions use `fn name(...) -> Type`. Parameter types precede parameter names. Public APIs should normally state return types explicitly.

```ct
fn calculateDamage(i32 base, f32 multiplier) -> f32 {\n    return base as f32 * multiplier;\n}
```

Class methods use Java/C#-inspired return-type-first declarations. Local bindings are name-first and may include an explicit type.

```ct
let health: i32 = 100;\nlet mut score: i64 = 0;\nconst MAX_HEALTH: i32 = 100;
```

### 3.2 Bindings and storage

`let` declares an immutable local binding.

`let mut` declares a mutable local binding.

`const` declares a compile-time constant and cannot be mutable.

`static` declares static storage duration.

Bindings and fields are immutable by default; mutation must be explicit.

### 3.3 Blocks, control flow and loops

Blocks use braces and may contain statements followed by an optional final expression. `if`, `while`, `for` and `loop` are supported. `for` supports both C-style iteration and collection iteration using `for item in items`. Condition parentheses are optional. `match` is the sole pattern-matching construct; there is no separate `switch` construct.

### 3.4 Construction

Ordinary object construction does not require `new`. Constructor-call syntax and struct initialization are distinct.

```ct
let player = Player("Alex", 100);\nlet named = Player(name: "Alex", health: 100);\nlet position = Vector2 { x: 10.0, y: 20.0 };
```

Named arguments use `name: value`. Constructor and struct initialization must respect visibility, field invariants and required initialization.

### 3.5 Expressions and precedence

The ternary conditional operator `?:` is excluded. `if` expressions are used instead. `!` is logical negation only and is not an unwrap operator. Generic calls may use `::<...>` to avoid parsing ambiguity, for example `convert::<String>(value)`.

### 3.6 Evaluation order

Expressions evaluate left-to-right.

Each operand and argument is evaluated exactly once.

Function arguments evaluate left-to-right.

Assignment evaluates target components first, then the right-hand side, then performs the operation/store.

Compound assignment evaluates its target exactly once.

`&&`, `||` and `??` short-circuit.

Only the selected conditional or match branch executes.

Cleanup and ownership rules govern destruction order.

### 3.7 Numeric literals and arithmetic

Unsuffixed integer literals default to i32; unsuffixed floating-point literals default to f64. Contextual type information takes precedence.

If a literal cannot be represented in its inferred/contextual type, compilation reports an error.

Numeric suffixes select an explicit numeric type; exact suffix spelling is part of the final grammar appendix.

Implicit numeric conversions are permitted only when every possible source value is preserved.

f32 to f64 is permitted; integer-to-float conversion is explicit.

Safe integer arithmetic is checked. Overflow, division by zero and invalid shift counts produce an arithmetic panic.

There is no implicit wrapping arithmetic.

### 3.8 Lambdas, patterns and attributes

```ct
let square = x => x * x;\nlet process = (x, y) => {\n    let result = x + y;\n    return result * 2;\n};
```

Lambdas support concise and block forms with safe captures. Match patterns support wildcard, binding, literal, tuple, struct, variant, range, nested and or-pattern forms, with guards. Attributes use unified `@attribute` syntax and are validated at compile time where applicable.

## 4. Type system

### 4.1 Primitive types

`char` is a 32-bit semantic Unicode scalar value. `f32` and `f64` follow IEEE 754 binary32 and binary64 semantics. Physical ABI layout for bool and char is target ABI-dependent unless explicitly constrained.

### 4.2 Type identity and inference

Types have canonical compiler identities represented conceptually by TypeId.

Semantic type identity is distinct from physical representation.

Nominal typing is the default. Structural compatibility is available only when explicitly requested.

Inference uses initializer expressions, explicit parameter types, expected return types and constraints.

Ambiguous inference is a diagnostic rather than a guess.

### 4.3 Generics, traits and interfaces

Generics use angle brackets and `where` constraints.

Generics are monomorphized by default; shared generic implementations are permitted where type-system and target constraints allow.

`@monomorphize` requests specialization; `@shared` requests shared generic implementation where supported.

Traits express compile-time capabilities and normally use static dispatch.

Interfaces express runtime behavior and normally use dynamic dispatch.

Trait and interface inheritance are separate systems. Adaptation between them is explicit.

Associated types support required declarations, defaults, constraints and generic associated types.

Variadic generics support parameter packs, expansion and constraints.

### 4.4 Conversion and overload rules

Conversion ranking is deterministic: exact match, identity-preserving upcast, safe implicit conversion, generic substitution, then explicit conversion only when requested. Fallible conversions are never silently inserted. `as?` performs a fallible conversion and returns Optional. Overload resolution must select one unique best candidate or report ambiguity.

Mixed arithmetic requires a unique common type. Integer-to-float and narrowing/sign-changing conversions require explicit conversion.

### 4.5 Refinement and bounded dependent-like types

Refinement types attach predicates to base types. The compiler may prove predicates at compile time; otherwise runtime validation is required. Evidence is retained as type information. Operations that invalidate the predicate must revalidate or discard the refinement. Conversion to the base type discards refinement evidence.

Dependent-like types may depend only on compile-time-known values. CT does not provide unrestricted full dependent types or a general proof assistant.

### 4.6 Variance

Immutable output positions may be covariant.

Input-only positions may be contravariant.

Mutable or ownership-sensitive storage is invariant unless safety is proven.

Associated type equalities participate in type compatibility and ambiguity checking.

## 5. Optional values and error handling

### 5.1 Optional

The canonical spelling is `Optional<T>`; `T?` is shorthand for `Optional<T>`. It is not a separate nullable-reference model. `null` represents absence. Non-nullable types are the default, and Optional cannot contain null as an ordinary inner value.

```ct
let maybeName: Optional<String> = null;\nlet displayName = maybeName.orElse("Unknown");\nlet shortName: String? = "CT";
```

Optional absence and Result failure are distinct. Postfix `?` in an Optional-compatible function propagates absence.

### 5.2 Result

`Result<T,E>` represents expected success or failure through `Ok(value)` and `Err(error)`. Postfix `?` extracts success or propagates a compatible error. Error propagation permits exact type identity or an unambiguous infallible conversion only.

### 5.3 Exceptions, panic and cleanup

Exceptions use `try`, `catch` and `throw`. Exceptions are distinct from Result errors and Optional absence. `?` does not catch or convert exceptions. A panic represents a fatal runtime failure or violated invariant and follows configured abort or unwind behavior.

`defer` registers cleanup executed in reverse registration order on scope exit, return, propagation, exception unwind and supported cancellation cleanup.

An active failure remains primary if cleanup also fails.

Secondary cleanup failures are suppressed/recorded when safely possible.

A panic during active unwinding is fatal.

Abort terminates without a general cleanup guarantee.

Foreign exceptions cannot cross unsupported ABI boundaries.

## 6. Ownership, borrowing and memory model

### 6.1 Memory domains

Memory-domain conversions are explicit. Owned-to-Shared and Owned-to-Gc transfers are supported by explicit operations. Shared-to-Weak is supported. Weak-to-Shared is fallible. Shared-to-Owned requires unique extractability. Gc-to-Owned requires supported unique safe extraction. Shared and GC domains do not implicitly convert into one another.

### 6.2 Moves and Copy

A value has one owner unless its type is Copy or uses a shared ownership model.

Moving transfers ownership and invalidates the source place for the moved portion.

Copy is permitted only for types that satisfy the Copy contract.

Partial moves are tracked per field.

Moved or uninitialized fields are not destroyed a second time.

User destructors cannot access moved or uninitialized fields.

### 6.3 Borrowing and lifetimes

`&T` creates an immutable borrow; multiple compatible immutable borrows may coexist.

`&mut T` creates an exclusive mutable borrow.

A borrow cannot outlive its referent.

A function cannot return a reference to a local value that does not outlive the return.

Disjoint fields may be independently borrowed when non-overlap is proven.

Borrow validity is flow-sensitive and checked across control-flow paths.

A borrow may cross async suspension only if its referent remains valid in the future state.

### 6.4 Shared ownership and interior mutability

Shared<T> uses strong reference counting; Weak<T> uses weak references and upgrades fallibly. Cross-thread reference counting must use appropriate atomic operations. Cycles are permitted; weak references are the primary cycle-management mechanism, with optional cycle detection.

Interior-mutability abstractions include Cell, RefCell, Mutex, RwLock and Atomic. RefCell performs runtime borrow checks. These abstractions do not bypass Send/Sync or safe-code rules.

### 6.5 Garbage collection

The optional GC is hybrid: generational, incremental and concurrent, with moving and non-moving allocation modes. The runtime tracks roots from stacks, registers, tasks, statics and registered foreign references. Moving collection updates tracked references. Pinning prevents relocation while active but does not extend lifetime.

Collection may be automatic, manual or hybrid and configurable. `gc.collect()` requests collection but does not guarantee immediate reclamation of every unreachable allocation. GC configuration cannot disable required root tracking or invalidate live references.

### 6.6 Destruction and finalization

Owned values and Shared values have deterministic destruction.

Destruction follows reverse initialization/registration order.

Cleanup applies to normal exits, returns, break/continue, propagation, exception unwinding and supported async cancellation.

Finalizers are distinct from destructors, have unspecified timing/order and must not perform critical external-resource cleanup.

External resources require explicit lifecycle management regardless of memory domain.

Resurrection from destructors is prohibited.

### 6.7 Unsafe code

Unsafe operations require an explicit `unsafe` context, including calls to unsafe functions. Unsafe code does not disable unrelated type, ownership or lifetime checks. Libraries may provide safe wrappers around internal unsafe implementations.

## 7. Object system and OOP

### 7.1 Structs and classes

Structs generally have value semantics, are commonly stored inline and are deterministically destroyed.

Structs may implement traits and interfaces but do not inherit from classes.

Classes have reference semantics and identity; allocation/ownership domain is not implied by class syntax.

Classes support multiple class inheritance.

Composition is first-class and inheritance is optional.

### 7.2 Constructors and initialization

CT supports constructors, factory methods, named arguments and object initializers. An object cannot become observable until required fields and parent subobjects are initialized. Parent constructors are selected automatically only when exactly one valid initialization path exists; otherwise explicit `: super(...)` is required.

### 7.3 Multiple inheritance

Non-virtual base subobjects are distinct.

Virtual inheritance shares a virtual base subobject.

Virtual bases initialize once, followed by non-virtual direct bases in declaration order, fields in declaration order and the constructor body.

Destruction reverses initialization order.

Inherited method conflicts require explicit resolution.

Parent subobjects initialize exactly once.

Constructor failure destroys only already initialized subobjects and fields.

```ct
class Left extends virtual Base {}\nclass Right extends virtual Base {}\nclass Final extends Left, Right {}
```

Explicit base selection may use a form such as `super<Base>.method()`.

### 7.4 Methods, properties and dispatch

Methods are non-virtual by default.

`virtual` declares runtime-dispatched methods; `override` marks overrides.

`final` prevents further inheritance/overriding where applied.

Covariant return types are allowed when safely substitutable.

Properties support automatic, computed, read-only and custom get/set accessors.

Getter and setter accessibility may be controlled independently.

Properties participate in inheritance under the same virtual/override rules.

### 7.5 Destructors

Destructors use `~TypeName()` syntax. Their invocation depends on the ownership domain. Owned and Shared instances are deterministically destroyed; GC-managed objects are reclaimed nondeterministically and may have restricted finalization support.

## 8. Concurrency and asynchronous execution

### 8.1 Core model

Safe code has no data races. Immutable data may be shared concurrently. Shared mutable data requires synchronization or a supported atomic abstraction. Unsafe code may bypass safety guarantees but must be explicit.

### 8.2 Threads, tasks and futures

```ct
let worker = Thread.spawn(|| { performWork(); });\nworker.join();\n\nasync fn downloadData() -> Data { ... }\nlet result = await downloadData();
```

Async function calls create lazy futures. Execution begins when polled or explicitly scheduled. Async functions lower to state machines. Cancellation is cooperative; dropping/cancelling a future destroys owned state and performs required cleanup, but does not roll back external side effects.

### 8.3 Send and Sync

Send and Sync are compiler-verified capabilities. Send permits safe transfer across threads; Sync permits safe shared access across threads. They cannot be user-implemented to bypass safety checks. Task migration requires the task state to satisfy Send.

### 8.4 Atomics and memory orders

Invalid memory-order/operation combinations are compile-time errors. Only supported atomic representations and operations are accepted.

### 8.5 Synchronization

CT provides Mutex, RwLock, Semaphore, ConditionVariable, Barrier, Once, Monitor, Atomic and Channel abstractions. `synchronized(lock) { ... }` evaluates the monitor once, acquires it and releases it on all valid scope exits. Monitors are reentrant. Instance synchronized methods lock the monitor associated with `this`. Deadlock freedom is not guaranteed.

### 8.6 Structured parallelism

```ct
parallel {\n    processImage(image1);\n    processImage(image2);\n    processImage(image3);\n}
```

Parallel branches obey ownership, borrowing, Send and Sync. They cannot outlive the parent scope. The parent joins branches and performs cleanup. Multiple failures are reported in source declaration order; cooperative cancellation of remaining branches may be requested after failure.

## 9. Modules, packages and visibility

### 9.1 Modules and imports

CT supports file-based and explicitly declared modules. Files may form modules based on project location; explicit module boundaries are available. Packages group modules. Circular module dependencies are restricted and diagnosed.

```ct
module game.player;\nimport game.physics.Vector;\nimport game.physics.*;\nimport game.physics.Vector as Vec;
```

Individual and wildcard imports are supported. Explicit imports take precedence over wildcard imports. Ambiguous names are diagnosed. `.` accesses members; `::` qualifies modules and associated items.

### 9.2 Visibility

### 9.3 Module initialization

Module initialization follows dependency order. Cycles are diagnosed. Initialized module-level owned state is destroyed in reverse initialization order during ordinary shutdown.

## 10. Compile-time programming, macros and reflection

CT supports deterministic compile-time execution through `comptime` functions and expressions, including constants, type generation, reflection, validation, generic specialization and macro support. Compile-time code cannot silently depend on runtime values.

Filesystem, network, environment and external-process access require explicitly granted build capabilities. Capability-dependent inputs participate in build cache identity. Compile-time execution is bounded by compiler-configured resource limits.

### 10.1 Macros

Declarative and procedural macros are supported.

Procedural macros may be written in CT or supplied as external plugins.

Macros operate primarily on structured syntax/token APIs rather than raw textual replacement.

Generated code is parsed and receives normal semantic checks.

Macro expansion is hygienic by default; explicit capture is required to intentionally refer to caller-scope names.

Expansion is bounded and source maps are preserved for diagnostics.

### 10.2 Reflection

Compile-time reflection and runtime reflection are separate. Runtime reflection is optional and configurable per type/module through attributes such as `@reflect`. Runtime metadata is emitted only as required by the configured reflection contract.

## 11. ABI and interoperability

### 11.1 Representation

Ordinary object layout is compiler-controlled. Explicit attributes include `@repr(C)`, `@packed` and `@align(N)`. `@repr(C)` requests target C ABI compatibility only for supported contained types and declarations. Packed access may be unaligned and must be handled safely.

### 11.2 Calling conventions and ownership

An ABI contract defines parameter/return passing, aggregate layout, symbol names, ownership transfer, failure boundaries, runtime metadata and ABI version. Foreign boundaries require explicit borrowing, transfer, retention, root registration or destruction contracts.

### 11.3 Backends

LLVM is an implementation dependency, not the language specification. All backends must preserve CT semantics or diagnose unsupported features. Cross-compilation is supported.

### 11.4 ABI compatibility

Ordinary compiler ABI may evolve. Stable binary contracts require explicit ABI versions. Source compatibility does not imply binary compatibility.

## 12. Runtime and standard library

### 12.1 Runtime architecture

The runtime is modular. A small core provides startup/shutdown, panic handling, basic allocation, metadata and stack traces. Optional components include GC, async scheduling, concurrency, exceptions and reflection. Only required components should be linked.

### 12.2 Allocators

Custom allocator interfaces and built-ins are supported: general-purpose, arena, pool, stack and fixed-size allocators. An example API is `ArenaAllocator.new(...)`.

### 12.3 Standard library modules

```ct
ct.std\n├── core\n├── collections\n├── strings\n├── math\n├── io\n├── filesystem\n├── networking\n├── concurrency\n├── async\n├── time\n├── reflection\n├── serialization\n├── compression\n├── crypto\n├── process\n├── environment\n└── testing
```

### 12.4 Collections

The collection family includes Array<T>, Vector<T>, LinkedList<T>, HashMap<K,V>, HashSet<T>, TreeMap<K,V>, TreeSet<T>, Queue<T>, Deque<T>, Stack<T>, Heap<T>, PriorityQueue<T>, BitSet and immutable collection variants.

Indexing is checked by default. `array[index]` performs checked access; `.get(index)` returns Optional<T>. Unchecked access requires an explicit unsafe API/context. Release optimization must not silently remove checked-index semantics.

### 12.5 Strings and text

String uses UTF-8 as its primary representation. String is owned and growable; StringView is borrowed; ByteString represents arbitrary bytes. UTF-16 interoperability is supported. APIs distinguish byte length, Unicode scalar count and grapheme count.

### 12.6 I/O, filesystem and networking

I/O supports buffered/unbuffered access, files, directories, metadata, permissions, memory-mapped files, standard streams, environment variables and process management. Filesystem APIs have synchronous and asynchronous forms. TCP, UDP and DNS belong to core networking; HTTP, TLS and WebSocket are separately selectable official packages.

### 12.7 Math, graphics and serialization

Math includes vectors, matrices, quaternions, complex numbers, random utilities, geometry, interpolation, trigonometry and SIMD. Low-level graphics APIs belong to the official ecosystem; high-level frameworks remain separate. Serialization provides JSON, binary, XML and custom-format frameworks, with compile-time generation and optional runtime reflection.

### 12.8 Error and platform conventions

Expected failures use Result<T,E>, absence uses Optional<T>, and exceptions represent exceptional failures. Portable APIs are preferred; platform-specific extensions are explicit. Synchronous and asynchronous APIs should share implementations where practical.

## 13. Compiler architecture

### 13.1 Pipeline

```ct
Source\n  -> Lexer / Parser\n  -> Macro Expansion / Resolution\n  -> Semantic Analysis\n  -> TIR-H\n  -> TIR-M\n  -> TIR-L\n  -> Optimization / Backend\n  -> Executable or Target Artifact
```

The compiler is one main executable with modular internals. The language owns its intermediate representation; LLVM IR, JVM bytecode, CLR IL and WebAssembly are backend outputs, not the definition of CT semantics.

### 13.2 Intermediate representation

TIR uses stable identities such as ModuleId, FunctionId, TypeId, GenericId, BlockId, ValueId, PlaceId, ScopeId, RegionId, SourceId and InstanceId. Semantic type identity is separate from physical layout.

### 13.3 TIR invariants and verification

All IDs and references are valid.

Operands have correct types.

Every basic block has exactly one terminator.

CFG edges and SSA merges are valid.

Ownership is unique where required; no use-after-move or double-drop.

Borrow lifetimes and exclusivity are valid.

Destruction occurs exactly once where required.

Evaluation order and observable behavior are preserved.

Async references remain valid across suspension.

Generic specialization preserves semantics.

Target lowering preserves behavior or reports unsupported features.

Optimization must not introduce undefined behavior.

### 13.4 Frontend architecture

The frontend contains source management, lexer, parser, macro expansion, module/name resolver, type checker, semantic analyzers and TIR-H construction. Parsing uses recursive descent with Pratt expression parsing. Error recovery creates explicit error nodes. Name resolution uses declaration indexing followed by reference resolution.

### 13.5 Optimization

Optimization is multi-level and uses a modular pass manager. Supported optimizations include constant folding/propagation, dead-code elimination, inlining, devirtualization, escape analysis, loop and memory optimizations, ownership-aware optimization, SIMD/vectorization, LTO and PGO.

Optimizations must preserve moves, drops, borrows, aliasing, destruction order, synchronization, atomics, cleanup and observable effects. Floating-point optimization respects IEEE behavior unless a separately specified mode exists; no relaxed FP mode is assumed.

### 13.6 Profiles and attributes

`@inline` is an optimization hint; `@noinline` is a constraint; `@optimize(false)` suppresses ordinary optimization in scope while retaining mandatory lowering, validity and safety operations.

### 13.7 Incremental compilation

Incremental compilation is the default. Caches may include tokens, AST, module index, symbols, types, semantic analysis and TIR-H. Cache identity includes compiler/IR compatibility, configuration, source and generated inputs, dependencies, target, ABI, profile and relevant external build inputs. Cached IR is verified before use.

### 13.8 Debugging and diagnostics

The compiler provides source-level diagnostics, source-mapped stack traces, debug symbols, configurable warnings-as-errors and runtime sanitizers. Debug information accounts for macro expansion, inlining, generic specialization, async lowering and generated cleanup.

## 14. Build system and package manager

### 14.1 Project layout

```ct
MyGame/\n├── ct.toml\n├── ct.lock\n├── src/\n├── tests/\n├── benchmarks/\n├── assets/\n└── build/
```

The integrated build system supports external tools. Workspaces group packages while preserving package identities. Build tasks form a deterministic DAG and may run in parallel when dependencies allow.

### 14.2 Dependency sources and resolution

Dependencies may come from the central registry or Git. Registry packages use semantic versioning and immutable published versions. Git branches/tags/commits resolve to a pinned commit in the lockfile. Resolution detects conflicts and cycles, verifies integrity and records exact results.

### 14.3 Security

Checksums are verified.

Git dependencies are pinned to resolved commits in the lockfile.

Package extraction is safe against path traversal and malformed archives.

Ordinary dependency resolution does not execute arbitrary package code.

Build-time execution requires explicit capability and permission.

Credentials are not stored in manifests or lockfiles.

Untrusted package input is treated as untrusted data.

### 14.4 CLI

```ct
ct init | ct new | ct build | ct run | ct check | ct test | ct bench\nct fmt | ct doc | ct clean | ct package | ct add | ct remove\nct update | ct tree | ct publish | ct language-server
```

Normal builds honor the lockfile. `ct build --locked` requires it to be current. Updates are explicit through `ct update` or `ct update <package>`.

## 15. IDE and language server

The compiler frontend and semantic engine are the single source of truth. `ct language-server` provides LSP services for IntelliJ, VS Code, Neovim and other compatible editors. The official IntelliJ plugin supplies editor and project integration without reimplementing language semantics.

Syntax and semantic highlighting.

Context-aware completion.

Go to declaration, find usages and rename/refactoring.

Inline diagnostics, quick fixes and inspections.

Shared `ct fmt` formatting.

Project/package management and build/run configurations.

Debugger integration through backend adapters.

Ownership/lifetime, generic/trait, macro, TIR and async-state visualization where available.

Incremental document snapshots; stale results must not overwrite newer document state.

## 16. Testing and conformance

### 16.1 Specification-driven tests

Every normative rule should have a stable rule identifier and linked conformance tests, including positive and negative examples, expected diagnostics and target restrictions.

### 16.2 Test layers

### 16.3 Testing techniques

Differential testing between debug and optimized builds.

Regression test for every confirmed compiler bug.

Fuzzing of lexer, parser, macro system, type checker, TIR and optimizer.

Property-based tests for formatter idempotence, parse/print behavior, ownership and optimization.

Stress tests for runtime, GC, RC, concurrency and async.

Benchmark metadata records compiler, target, profile, hardware, workload, warmup and repeated measurements.

### 16.4 CI levels

CI is organized into fast checks, pull-request validation, full scheduled testing and release validation. A backend or feature is not declared conformant merely because it compiles a sample program.

## 17. Global invariants

## 18. Formalization register and resolved D1 issues

D1's issue register contained 57 tracked items. All have a design-level resolution in the project decisions and formalization chapters. The following grouping records their subject coverage.

### 18.1 Remaining specification-production tasks

Assemble one complete EBNF grammar and mechanically validate it.

Publish exact grammar for advanced generic, refinement and trait/interface adaptation declarations.

Finalize exact numeric literal suffix spellings.

Publish complete machine-readable ct.toml schema.

Publish complete machine-readable ct.lock schema.

Publish complete diagnostic data schema.

Create normative conformance tests linked to stable rule identifiers.

Perform independent review and freeze a validated specification revision.

## 19. Compiler implementation roadmap (D2 planning)

D1 defines what CT is intended to mean. D2 will define how to implement it. The architecture is already established at a high level, but no implementation is claimed.

Select implementation language and establish repository structure.

Define compiler module boundaries and internal APIs.

Implement source manager, diagnostics and lexer.

Implement AST and parser from the finalized grammar.

Implement module/name resolution and canonical type representation.

Implement type checking, inference and overload resolution.

Implement ownership, borrow and lifetime analysis.

Construct and verify TIR-H.

Lower to TIR-M with explicit CFG, ownership and cleanup.

Implement the first LLVM native backend.

Implement core runtime, then optional runtime components.

Build a minimal vertical slice, test harness and CI.

Expand to WebAssembly, JVM, .NET and GPU according to target capability plans.

Develop the LSP and official IntelliJ plugin against shared compiler APIs.

Implementation choices such as Rust for the compiler implementation language remain recommendations until explicitly accepted. The first implementation milestone should be a small end-to-end compiler that parses, type-checks and compiles a minimal CT program, rather than attempting the entire language at once.

## Appendix A. Representative syntax

### A.1 Structs and classes

```ct
struct Vector2 {\n    f32 x;\n    f32 y;\n}\n\nclass Player {\n    private String name;\n    private i32 health;\n\n    public Player(String name, i32 health = 100) {\n        this.name = name;\n        this.health = health;\n    }\n\n    public i32 getHealth() {\n        return health;\n    }\n}
```

### A.2 Properties

```ct
public i32 Health { get; set; }\npublic String Name { get; private set; }
```

### A.3 Ownership and borrowing

```ct
fn inspect(&Player player) -> void { ... }\nfn update(&mut Player player) -> void { ... }\nlet shared = Shared<Player>.new(player);\nlet weak = shared.downgrade();
```

### A.4 Error handling

```ct
fn loadConfig() -> Result<Config, ConfigError> {\n    let text = readFile("config.ct")?;\n    return parseConfig(text);\n}
```

### A.5 Attributes and representation

```ct
@repr(C)\n@align(16)\nstruct Vertex {\n    f32 x;\n    f32 y;\n    f32 z;\n}
```

### A.6 Compile-time

```ct
comptime fn makeTable(i32 count) -> Array<i32> {\n    ...\n}
```

### A.7 Concurrency

```ct
let counter = Atomic<i64>.new(0);\ncounter.increment();\n\nlet monitor = Monitor.new();\nsynchronized(monitor) {\n    updateSharedState();\n}
```

## Appendix B. Architectural component map

```ct
compiler/\n  source/ diagnostics/ lexer/ parser/ macros/ resolver/\n  types/ semantics/ tir/ optimizer/ codegen/ driver/\nruntime/\n  core/ memory/ gc/ async/ concurrency/ exceptions/\nstdlib/\n  core/ collections/ strings/ math/ io/ filesystem/ networking/\n  concurrency/ async/ time/ reflection/ serialization/ testing/\ntools/\n  cli/ language-server/ intellij-plugin/ formatter/ docs/ test-runner/
```

This is an architectural map, not a finalized source repository layout. D2 will turn it into concrete packages, modules, dependencies and interfaces.

## Appendix C. Important implementation caveats

No compiler, runtime, standard library, backend, package manager, LSP or IntelliJ plugin is claimed to be implemented by this document.

The EBNF and machine-readable schemas still need assembly and mechanical validation.

Some advanced syntax examples are illustrative and must be reconciled with the final grammar before parser implementation.

Backend support is incremental; a language feature being specified does not mean every backend can support it.

The specification must remain the semantic authority. Backend constraints may restrict availability, but must not silently redefine behavior.

| Status | Meaning |
| --- | --- |
| Proposed | A candidate idea not yet accepted as a language rule. |
| Accepted | A design decision has been approved. |
| Specified / resolved | The decision has been formalized at the design level. |
| Implemented | Working code exists. |
| Tested | Automated or manual tests have exercised the implementation. |
| Conformant | The implementation passes the applicable specification tests. |
| Stable | The feature and its compatibility contract are considered mature. |

| ID | Requirement |
| --- | --- |
| CT-001 | Statically typed language. |
| CT-002 | Strong type checking. |
| CT-003 | Type inference. |
| CT-004 | Memory safety in safe code. |
| CT-005 | Explicit unsafe operations. |
| CT-006 | Optional garbage collection. |
| CT-007 | Deterministic resource destruction. |
| CT-008 | Zero-cost abstractions where feasible. |
| CT-009 | Native compilation without a mandatory VM. |
| CT-010 | Multiple compilation backends. |

| Precedence (high to low) | Operators / constructs |
| --- | --- |
| Postfix | call, indexing, member access `.`, optional member `?.`, propagation `?` |
| Unary | `!`, unary `+`, unary `-`, bitwise complement, borrow/move forms |
| Multiplicative | `*`, `/`, `%` |
| Additive | `+`, `-` |
| Shift | shift operators |
| Relational | `<`, `<=`, `>`, `>=`, `is`, `as?` |
| Equality | `==`, `!=` |
| Bitwise | `&`, `^`, `\|` |
| Logical | `&&`, `\|\|` |
| Coalescing | `??` |
| Range | `..` exclusive end, `...` inclusive end |
| Assignment | `=`, compound assignments; right-associative |

| Category | Types |
| --- | --- |
| Signed integers | i8, i16, i32, i64, i128 |
| Unsigned integers | u8, u16, u32, u64, u128 |
| Floating point | f32, f64 |
| Other primitives | bool, char, void, never, usize, isize |

| Domain | Model | Reclamation |
| --- | --- | --- |
| Owned | One owner; moves transfer ownership; deterministic destruction. | At scope/owner end or explicit transfer. |
| Shared | Reference counting through Shared<T> and Weak<T>. | When final strong reference disappears. |
| Managed | Tracing GC through Gc<T>. | Nondeterministic collector reclamation. |

| Order | Meaning |
| --- | --- |
| Relaxed | Atomicity without synchronization ordering. |
| Acquire | Acquire ordering for following operations. |
| Release | Release ordering for preceding operations. |
| AcqRel | Acquire and release on read-modify-write operations. |
| SeqCst | Sequentially consistent total order; default when unspecified. |

| Visibility | Access |
| --- | --- |
| private | Declaring class/type. |
| protected | Declaring type and derived types, with stricter instance access. |
| internal | Current module. |
| package | Current package. |
| public | External modules. |

| Backend | Purpose / constraints |
| --- | --- |
| LLVM native | First implementation priority; x86-64, ARM64 and RISC-V 64-bit targets. |
| WebAssembly | Browser and WASI environments; explicit environment constraints. |
| JVM | Compatible bytecode and metadata; explicit Java interoperability. |
| .NET | CLR assemblies and metadata; explicit .NET interoperability. |
| GPU | Specialized subset with host/device boundary, memory spaces, kernels and supported atomics. |

| IR level | Role |
| --- | --- |
| AST | Source-oriented syntax and source locations. |
| TIR-H | Typed semantic representation: canonical types, generics, ownership, borrows, patterns, async and source mapping. |
| TIR-M | Control-flow representation: CFG, SSA values, places, ownership operations, borrows, cleanup, failure edges and suspension. |
| TIR-L | Target-oriented representation: concrete layout, lowered calls, dispatch, runtime operations and ABI metadata. |

| Profile | Intent |
| --- | --- |
| debug | O0, debuggable builds. |
| release | O2 general optimized build. |
| release-fast | O3 performance-oriented build. |
| release-size | Size-oriented optimization. |
| sanitize | Safety instrumentation and runtime checks. |

| Layer | Coverage |
| --- | --- |
| Conformance | Normative language behavior and target restrictions. |
| Compiler components | Source manager, lexer, parser, macros, resolver, types, semantics, TIR and optimizer. |
| Safety | Ownership, borrows, lifetimes, Send/Sync, cleanup and memory domains. |
| Backend | Target capability, ABI and semantic equivalence. |
| Runtime/integration | GC, RC, async, concurrency, errors, standard library and startup/shutdown. |
| Performance | Benchmarks, optimization regressions and compile-time performance. |
| Compatibility | Language edition, compiler/runtime, ABI, manifest, lockfile and package compatibility. |

| Area | Invariant |
| --- | --- |
| Safety | Safe code has no undefined behavior caused by memory misuse or data races. |
| Unsafe | Unsafe operations are explicit and do not disable unrelated checks. |
| Ownership | Moves, borrows, destruction and memory-domain conversions obey their contracts. |
| Evaluation | Expressions preserve left-to-right, exactly-once evaluation. |
| Errors | Result, Optional, exceptions and panic remain distinct mechanisms. |
| Cleanup | Required cleanup executes on supported exits and failures. |
| Async | Suspension and cancellation preserve lifetime and cleanup guarantees. |
| Concurrency | Atomics and synchronization preserve their specified memory ordering. |
| Macros | Generated code undergoes ordinary semantic validation. |
| ABI | Ownership and failure boundaries are explicit. |
| Backends | Unsupported semantics are diagnosed, never silently approximated. |
| Build | Reproducibility requires declared inputs and verified dependencies. |
| Tooling | IDE and CLI behavior derives from shared compiler semantics. |

| Range | Area | Resolution |
| --- | --- | --- |
| D1-001 to D1-009 | Grammar and expression semantics | Resolved in D1-A; full grammar assembly and mechanical validation remain production work. |
| D1-010 to D1-017 | Type system | Resolved in D1-B. |
| D1-018 to D1-026 | Ownership and object lifecycle | Resolved in D1-C. |
| D1-027 to D1-035 | Errors, async and concurrency | Resolved in D1-D. |
| D1-036 to D1-041 | Compile-time execution and macros | Resolved in D1-E. |
| D1-042 to D1-050 | ABI, targets and runtime | Resolved in D1-F. |
| D1-051 to D1-057 | Project, build and tooling contracts | Resolved in D1-G. |
