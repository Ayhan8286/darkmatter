# Compiler Technology Evaluation and Recommendation

**Date:** 2026-12-26  
**Status:** Evidence-backed recommendation; see ADR 0003 for accepted decisions.

## Executive recommendation

Adopt **Rust for the compiler and core tooling**, define a **Darkmatter-owned typed intermediate representation (IR)** as the semantic boundary, and implement a **reference interpreter for verified IR** as the first execution engine. Keep native code generation behind a backend interface. Evaluate LLVM as the first native backend when language semantics and IR are stable. Defer MLIR until concrete optimization, tensor/dataflow, or heterogeneous-compute requirements justify its complexity.

This is a staged architecture, not a claim that one tool solves every future platform.

## 1. Requirements

The compiler must be maintainable long-term, safely process untrusted source, support multi-stage semantic analysis, preserve source locations and diagnostics, enable parallel work, support multiple backends, integrate with native libraries, and provide reproducible builds and tests.

## 2. Implementation language comparison

| Criterion | Rust | C++ | OCaml |
|---|---|---|---|
| Memory safety | Ownership and borrowing provide strong compile-time guarantees in safe code | Requires disciplined use of language features and analysis tools | Managed memory with garbage collection |
| Concurrency | Strong type-system support for thread-safety properties | Powerful facilities; correctness relies more on discipline and analysis | OCaml 5 supports multicore programming |
| Compiler suitability | Strong systems and compiler implementation fit | Excellent native LLVM/MLIR ecosystem | Excellent compiler-building tradition |
| LLVM/MLIR integration | LLVM C API wrappers exist; MLIR integration needs evaluation | Direct first-class C++ APIs | Typically bindings or FFI |
| Tooling | Cargo, rustfmt, Clippy, cross-platform compilation | Mature toolchains; build/dependency setup can be complex | Dune/opam and native/bytecode toolchains |
| Main trade-off | Learning curve and FFI complexity | Greater memory-safety burden in compiler code | Less direct fit for the broader systems/tooling ambitions |

### Rust

The official Rust project emphasizes memory and thread safety through ownership and its type system, while retaining systems-level performance and cross-platform use. This aligns with a compiler that parses untrusted input, maintains complex semantic data, and may eventually perform parallel work.

The Rust compiler development guide is a useful model for staged compiler representations: token streams, AST, typed representations, MIR, and backend IR.

**Risk:** Rust does not make unsafe code or FFI automatically safe. Backend boundaries must be isolated, audited, and tested. LLVM bindings also require careful version management.

### C++

LLVM and MLIR are implemented in and expose extensive C++ APIs. C++ would reduce friction when using those frameworks directly and is credible for a compiler centred on deep LLVM/MLIR integration.

**Risk:** The compiler's own source-processing and semantic layers carry a larger memory-safety burden. This is manageable, but it is not justified for the first milestone when Darkmatter can own its IR and isolate backend integration.

### OCaml

OCaml has strong compiler-building credentials, static typing, pattern matching, a mature compiler pipeline, native code generation, and a bytecode runtime. Its frontend documentation is a useful model for lexing, parsing, type checking, and modular compilation.

**Risk:** It is a less direct fit for the combined systems/runtime/tooling ecosystem and planned LLVM/MLIR and platform integration. It remains credible, but Rust offers a stronger overall balance for this project's combined ambitions.

## 3. IR and backend strategy

### Darkmatter-owned typed IR

The project owns the IR that expresses checked Darkmatter program semantics. It must have a written specification, explicit type/value/control-flow rules, source metadata, verifier checks, and positive/negative tests. Avoid building a generic IR framework before the language requires it.

### Why not LLVM IR as the only IR?

LLVM IR is a strong low-level optimizer and code-generation representation. It is not a substitute for a source-aware semantic representation that preserves Darkmatter-specific effects, capabilities, contracts, and diagnostics. Lowering too early would make language-level reasoning and backend independence harder.

### Why defer MLIR?

MLIR is designed for multi-level extensible representations, dataflow graphs, tensor programs, heterogeneous hardware, and progressive lowering. These may become important to Darkmatter's AI/ML ambitions.

However, MLIR adds a C++-centred build and integration surface. Do not pay that complexity before there are concrete operations and optimization passes that benefit from it. Re-evaluate when tensor/dataflow or heterogeneous accelerator work becomes a real milestone.

### Native backend

LLVM is the leading candidate because it provides mature target-independent optimization and code generation for many CPU targets. The exact integration route and version are not selected. Evaluate a Rust binding such as Inkwell and the LLVM C API against the selected LLVM release before committing to a dependency.

### First execution engine: reference interpreter

Implement an interpreter over verified typed IR. This is permanent, not disposable. It provides a reference implementation of execution semantics, a deterministic test oracle for later backends, a debugging mode, and a low-complexity way to validate the frontend-to-execution pipeline.

The interpreter is not the long-term performance strategy and does not preclude native or WebAssembly backends.

## 4. Component boundaries

| Component | Initial responsibility |
|---|---|
| Source database | Source text, file identity, spans, line/column mapping |
| Lexer | Tokens and lexical diagnostics |
| Parser | AST and syntax diagnostics |
| Semantic analysis | Name resolution and type checking |
| Typed IR | Explicit checked operations, types, control flow, source metadata |
| IR verifier | Reject malformed IR before execution or lowering |
| Interpreter | Execute verified IR according to language semantics |
| Backend interface | Stable boundary for future native/portable code generation |
| CLI | Project loading, checking, running, diagnostics, exit codes |

Start with a small modular Rust workspace. Split into separate crates only when a boundary has a clear dependency, testing, or reuse benefit.

## 5. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Rust learning curve | Small modules, documented invariants, incremental implementation |
| Backend FFI complexity | Isolate unsafe/FFI code in a narrow adapter |
| IR becomes too generic | Design only for specified v0.1 constructs |
| Interpreter/backend drift | Shared conformance and differential tests |
| MLIR added too early | Require a concrete target or optimization need and a new ADR |
| LLVM version churn | Pin toolchain versions and isolate LLVM-specific types |

## 6. Evidence and primary references

1. Rust language and systems goals: https://rust-lang.org/
2. Rust compiler pipeline and multiple IRs: https://rustc-dev-guide.rust-lang.org/overview.html
3. LLVM project and code-generation infrastructure: https://llvm.org/
4. MLIR language reference: https://mlir.llvm.org/docs/LangRef/
5. MLIR scope and intended use: https://mlir.llvm.org/
6. MLIR build requirements: https://mlir.llvm.org/getting_started/
7. OCaml design and compiler-building rationale: https://ocaml.org/about
8. OCaml compiler frontend: https://ocaml.org/docs/compiler-frontend
9. Inkwell Rust LLVM wrapper and compatibility notes: https://docs.rs/crate/inkwell/latest
10. llvm-sys LLVM C API bindings: https://docs.rs/crate/llvm-sys/latest

## 7. Decision status

Accepted: Rust for compiler/core tooling, Darkmatter-owned typed IR, and a permanent reference interpreter over verified IR.

Not yet accepted: specific LLVM binding/version, native backend implementation, MLIR integration, WebAssembly ABI, memory model, or final language semantics.
