# Darkmatter Compiler Blueprint

**Status:** Initial implementation blueprint  
**Depends on:** ADR 0003 and the future language semantics specification

## 1. Design rule

The compiler is a sequence of explicit transformations. Each stage has defined inputs, outputs, invariants, diagnostics, and tests. A later stage must not silently repair invalid output from an earlier stage.

## 2. Proposed pipeline

    Project manifest + source files
                 |
                 v
           Source database
                 |
                 v
                Lexer
                 |
                 v
               Parser
                 |
                 v
          Untyped AST + spans
                 |
                 v
       Name and module resolution
                 |
                 v
            Type checking
                 |
                 v
        Typed Darkmatter IR
                 |
                 v
             IR verifier
                 |
                 v
       Reference interpreter

Later, verified typed IR may lower through a backend adapter into native or portable code generation.

## 3. Component contracts

### Source database
Owns immutable source snapshots, file identifiers, byte offsets, and line/column mapping. Diagnostics refer to stable source spans, not reconstructed strings.

### Lexer
Converts source text into tokens. It preserves exact spans, reports invalid characters and malformed literals, avoids panics on arbitrary input, and has tests for Unicode, EOF, malformed input, and boundary cases.

### Parser
Converts tokens into an AST. It reports syntax errors with expected/found context, recovers where safe, does not embed type-system or runtime decisions, and has positive and negative grammar tests.

### Semantic analysis
Resolves declarations and names, checks visibility and types, and produces structured diagnostics. Exact type and effect rules must come from the language specification.

### Typed IR
Represents only semantically checked program constructs. It makes implicit operations explicit where required for execution and verification. Every node carries or can recover source provenance.

### IR verifier
Checks IR invariants independently of the frontend. The interpreter and every future backend accept only verified IR.

### Reference interpreter
Executes verified IR according to language semantics. It should produce deterministic results for deterministic programs and structured runtime diagnostics. Its behavior becomes a comparison oracle for future backends.

### Backend interface
Defines a backend-neutral contract for lowering verified IR. It must not leak LLVM, MLIR, or target-specific types into the frontend or semantic model.

## 4. Initial vertical slice

The first working milestone should be intentionally small:
1. One source file and one entry function.
2. Integer literals and a minimal arithmetic expression subset, only after grammar and overflow semantics are specified.
3. Parsing with source spans.
4. A minimal static type checker.
5. Typed IR construction and verification.
6. Reference interpretation of a valid program.
7. Clear diagnostics for malformed syntax and type errors.
8. Automated positive and negative tests.

Exact syntax and arithmetic semantics must be specified before implementation. Examples must not accidentally become normative.

## 5. Testing strategy

- Lexer tests: token kinds, spans, malformed tokens, Unicode and EOF.
- Parser tests: accepted syntax, rejected syntax, recovery, nesting limits.
- Semantic tests: name resolution, type mismatch, duplicate declarations.
- IR verifier tests: valid IR and deliberately malformed IR.
- Interpreter tests: each defined operation, errors, deterministic behavior.
- End-to-end tests: source to diagnostics or source to verified IR to result.
- Fuzzing: lexer/parser and serialized IR boundaries as infrastructure matures.
- Differential tests: compare future backends with the reference interpreter.

## 6. Initial Rust workspace direction

The repository may eventually use a Cargo workspace with modules/crates corresponding to clear subsystem boundaries, such as:
- darkmatter-source
- darkmatter-diagnostics
- darkmatter-syntax
- darkmatter-semantic
- darkmatter-ir
- darkmatter-interpreter
- darkmatter-cli

These are proposed boundaries, not a requirement to create every crate immediately. Start with a small workspace and split modules only when it improves dependency direction, independent testing, or reuse.

## 7. Not part of this blueprint yet

- Final source syntax or grammar.
- Ownership/borrowing or garbage-collection semantics.
- Full generic type system.
- Async/concurrency semantics.
- Package manager and dependency resolver.
- Native ABI and FFI.
- LLVM/MLIR integration details.
- WebAssembly runtime and sandbox contract.
