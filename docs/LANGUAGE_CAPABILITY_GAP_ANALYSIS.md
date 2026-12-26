# DM-LANG capability gap analysis

**Status:** Design analysis for issue #14; non-normative  
**Date:** 2026-12-26  
**Baseline:** Frozen DM-LANG-0.1 and the current Rust compiler

## Executive conclusion

DM-LANG-0.1 is a valid, tested language subset, but it is not yet practical for implementing a compiler. Its single function, single value type, straight-line execution, and expression-only arithmetic are intentionally too small.

The next version should first establish reusable program structure and control flow. It should not attempt to make the entire language self-hosting in one release. A useful v0.2 application language and a language/runtime capable of implementing the current compiler are related but distinct milestones.

Keep the accepted Rust compiler, Darkmatter-owned typed IR, and reference interpreter. Rust remains the bootstrap host and a permanent implementation and semantic reference even after self-hosting.

## Current compiler subsystem map

The current implementation is a compact Rust crate in src/lib.rs and src/main.rs. The compiler blueprint describes the longer-term pipeline. The table distinguishes language needs from facilities that can be supplied by a host API or standard library.

| Compiler subsystem | Current implementation | DM-LANG capability needed eventually | Likely layer |
|---|---|---|---|
| Source loading and spans | Rust strings, file I/O, byte offsets | Byte-addressable source buffers, lengths, source identifiers, file reads | Host API + standard library |
| Lexer | Character iteration, token vectors, strings, spans | Iteration, byte/character access, growable buffers, token records, string/byte slices | Core + standard library |
| Parser | Recursive-descent parser, AST nodes, boxed expressions | Functions, recursion or explicit stacks, tagged variants, growable collections, source spans | Core + standard library |
| AST representation | Rust enums/structs, vectors, boxes | Structs, enums/sum types, arrays/vectors, optional values | Core + standard library |
| Name/module resolution | HashMap and sequential local scopes | Maps/sets or deterministic alternatives; module identity and symbol tables | Standard library + module system |
| Type checking | Explicit Rust matches and semantic checks | Algebraic data types, pattern matching, type descriptors, diagnostic accumulation | Core + standard library |
| Typed IR construction | Rust-owned IR data structures | Records/variants, collections, IDs/indices, source provenance | Core + standard library |
| IR verification | Independent structural checks | Traversal, predicates, error lists, invariant checks | Core + standard library |
| Interpreter | Recursive evaluation and checked i64 operations | Runtime values, calls, explicit stack/frames, bounded execution | Core + runtime |
| Diagnostics | Structured records and source spans | Strings/formatting, vectors, source map, error/result values | Standard library + host API |
| CLI/build tooling | Argument parsing, process exit, filesystem | Process args, file I/O, path handling, process exit | Host API |
| Tests/conformance | Rust unit and integration tests | Assertions, test runner, fixtures, deterministic process/file APIs | Test framework + host API |
| Native backend (future) | Not implemented | Byte buffers, target descriptions, code emission or bindings | Backend API / host integration |

## What belongs where

Self-hosting does not require every capability to be a primitive in the language.

1. **Language core:** values, functions, static types, control flow, local bindings, evaluation order, recursion/stack semantics, and memory-safety rules.
2. **Standard library:** strings, byte slices, vectors, maps, formatting, sorting, and reusable data structures. These need specified behaviour and bounded failure modes.
3. **Compiler host/runtime API:** file access, command-line arguments, process exit, clocks where needed, and controlled filesystem operations. Capabilities must be explicit and permissionable; arbitrary ambient access is not acceptable.
4. **Build/module system:** source-file discovery, module identity, dependency graph, import visibility, compilation-unit boundaries, and reproducible build inputs.

The compiler can initially use a narrow, sandboxable host API. It does not need unrestricted operating-system access.

## Main gaps, in dependency order

### 1. Program composition

The compiler needs multiple functions, typed parameters, function calls, return values, and a defined call/stack model. Without these, the compiler cannot be decomposed into lexer, parser, semantic, IR, and interpreter functions.

### 2. Branching and predicates

Boolean values, comparisons, and conditional execution are required for token classification, parser decisions, diagnostics, and semantic rules. A minimal bool plus comparisons and an if expression is sufficient to begin; a general loop construct can follow.

### 3. Rich data representation

A compiler needs tokens, AST nodes, IR instructions, diagnostics, and tagged alternatives. Structs/records, enums/sum types, arrays/vectors, slices, and optional/result types are eventually essential. These can be staged rather than all introduced in v0.2.

### 4. Iteration and storage

The compiler needs to scan source, traverse trees, accumulate diagnostics, and manage symbol tables. Bounded arrays may be enough for early experiments, but a usable compiler needs dynamically sized collections and a clearly specified allocation/lifetime strategy.

### 5. Text and source handling

String/byte APIs, formatting, UTF-8 handling, and source maps are required for diagnostics and parsing. Byte offsets should remain the canonical span representation, consistent with v0.1.

### 6. Module and host boundaries

A compiler implementation needs multiple source files and controlled filesystem access. Modules and imports should be specified separately from package distribution and external dependency resolution.

### 7. Error propagation and testing

Compiler phases must return structured errors rather than aborting on ordinary invalid input. A standard result/error type, diagnostic collection, assertions, and a deterministic test runner are needed before self-hosted compiler parity can be trusted.

## Proposed sequencing

| Stage | Capability objective | Why |
|---|---|---|
| v0.2 | Multiple functions, parameters/calls, i64/bool, comparisons, conditional expression, lexical scopes, defined call-stack limits | Make non-trivial programs and reusable functions possible |
| v0.3 | Records/structs, enums, arrays/vectors, slices, while or for, pattern matching, Option/Result-style errors | Make compiler data structures and traversals practical |
| v0.4 | Strings/bytes, formatting, standard collections, module/import model, controlled file/process host API, test harness | Enable a multi-file compiler implementation |
| v0.5+ | Memory/resource model hardening, allocator/arena strategy, build graph, package boundary, compiler implementation in DM-LANG | Prepare a real stage-1 compiler |
| Bootstrap milestone | Build and verify DM-LANG compiler with Rust stage-0, then rebuild and compare | Establish trustworthy self-hosting |

This is a proposed dependency sequence, not a commitment that each stage maps to one release.

## Explicitly not required for first self-hosting

- Generics, traits, macros, reflection, async, concurrency, FFI, or a production package registry.
- Native code generation. The existing interpreter can execute stage-1 initially.
- AI-agent runtime or Studio integration.
- A complete platform SDK.

The first self-hosted compiler may be single-threaded, single-target, and interpreter-hosted, provided its resource and host capabilities are explicit.

## Risks and design questions still open

- Memory management and allocation strategy are not decided. Dynamic collections must not be specified as if allocation were free or unbounded.
- Recursion needs an explicit stack limit and deterministic overflow diagnostic.
- The exact if syntax and whether it is an expression or statement belong in the normative v0.2 spec.
- The host API needs capability boundaries and a sandbox policy before filesystem/process access is implemented.
- Unicode policy for identifiers and strings must be explicit; v0.1's ASCII identifier rule remains unchanged.
- A self-hosted compiler needs a stable source/build graph and reproducible inputs, not just a compiler source file.

## Recommendation

Approve a deliberately small v0.2 focused on multi-function typed programming and branching. Defer collections, strings, loops, modules, and host APIs until their contracts can be designed together. Do not claim that v0.2 alone makes Darkmatter self-hosting; it establishes the language structure on which later compiler-oriented capabilities can be built.
