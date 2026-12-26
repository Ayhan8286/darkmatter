# Darkmatter — Project State

**Last verified:** 2026-12-26  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** First compiler implementation (DM-LANG-0.1)  
**Implementation status:** A minimal Rust compiler and reference interpreter exist. The first 20 unit tests passed in GitHub Actions; final pinned-toolchain/CLI smoke validation is in progress.

This is the canonical factual snapshot. Update it from the live repository and actual test results at every substantial milestone.

## 1. Accepted architecture

ADR 0003 accepts:
- Rust for compiler and core developer tooling.
- A Darkmatter-owned typed semantic IR.
- A permanent reference interpreter that executes verified IR.
- Backend-neutral interfaces for future code generation.
- LLVM as the leading native-backend candidate, without selecting a binding/version yet.
- MLIR deferred until concrete requirements justify it.

Authoritative records:
- `decisions/0003-rust-compiler-core-and-semantic-ir.md`
- `docs/TECHNOLOGY_DECISION_BRIEF.md`
- `docs/COMPILER_BLUEPRINT.md`

## 2. Normative language specification

**Specification:** DM-LANG-0.1  
**Primary file:** `spec/V0.1_LANGUAGE_SPEC.md`  
**Grammar extract:** `spec/V0.1_GRAMMAR.ebnf.md`  
**Status:** Draft for implementation; normative for the defined v0.1 subset.

The subset defines one `fn main() -> i64`, one UTF-8 source file, ASCII identifiers, decimal integer literals, line comments, immutable `let` bindings, i64 expressions, parentheses, unary negation, arithmetic operators, sequential name visibility, no shadowing, checked arithmetic, division/remainder behavior, diagnostic categories, source spans, and conformance examples.

Features outside the specification are unsupported: multiple functions/modules, parameters, booleans, strings, floats, assignment, mutation, conditionals, loops, generics, heap/memory model, concurrency, async, FFI, macros, ABI, and package system.

## 3. Implemented source tree

- `Cargo.toml` — Rust crate manifest; no third-party dependencies.
- `rust-toolchain.toml` — pins Rust 1.101.0.
- `src/lib.rs` — lexer, parser, AST, name resolution, typed IR, verifier, interpreter, and unit tests.
- `src/main.rs` — `dm check` and `dm run` CLI.
- `examples/hello.dm` — first executable example.
- `.github/workflows/ci.yml` — formatting, Clippy, test, and CLI smoke checks.

The implementation is intentionally a single crate for now; split modules/crates when there is a concrete dependency, testing, or reuse benefit.

## 4. Verified test evidence

GitHub Actions run #11:
https://github.com/Ayhan8286/darkmatter/actions/runs/51922884315

Observed results:
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo test --all-targets`: 20 passed, 0 failed.

The subsequent toolchain pin to Rust 1.101.0 and CLI smoke-test addition require their own final CI confirmation before being treated as verified on the latest commit.

## 5. Current implementation capabilities

- Tokenizes v0.1 source and retains UTF-8 byte spans.
- Parses the single-entry-function grammar and arithmetic expressions.
- Validates the required `main` entry point.
- Resolves local names sequentially and rejects duplicate/unresolved/forward references.
- Lowers valid programs to typed i64 IR.
- Independently verifies local slot availability and IR type/slot invariants.
- Interprets verified IR with checked i64 arithmetic.
- Reports compile-time and runtime diagnostic codes.
- CLI can check and run one source file.

## 6. Known limitations and not yet implemented

- The parser currently reports the first compile-time error rather than accumulating multiple diagnostics.
- No formatter, language server, REPL, project manifest, multi-file compilation, or package manager.
- No native LLVM backend or WebAssembly backend.
- No runtime/SDK beyond the reference interpreter.
- No memory/ownership/GC model, concurrency, async, FFI, macros, generics, or advanced type system.
- No AI-agent runtime or Studio.
- License remains undecided.
- No external dependencies are used by the initial compiler crate.

Do not claim support for any feature outside DM-LANG-0.1.

## 7. Tracking

- Issue #1: compiler foundation evaluation — initial core decisions accepted in ADR 0003; backend choices remain intentionally deferred.
- Issue #2: define the first language subset — completed and closed.
- Issue #3: implement the Rust compiler vertical slice — active; implementation and initial tests exist, final CI confirmation and review remain.

## 8. Environment and validation

The assistant's local container does not have `rustc` or `cargo`. Validation is performed through the repository's GitHub Actions runner. Report only actual run results, not assumed local execution.

## 9. Session log

### 2026-12-26 — DM-LANG-0.1
- Added normative language subset and grammar.
- Defined lexical, syntax, name, type, arithmetic, diagnostic, and source-span rules.

### 2026-12-26 — First compiler implementation
- Added Rust crate, lexer, parser, semantic name resolution, typed IR, IR verifier, reference interpreter, CLI, and example.
- Added tests for arithmetic, precedence, name errors, overflow, division/remainder behavior, minimum i64, parser errors, and invalid IR.
- GitHub Actions run #11 passed formatting, Clippy, and 20 tests.
- Pinned toolchain to Rust 1.101.0 and added CLI smoke checks; final validation pending.

## 10. Exact next actions

1. Confirm CI passes on the latest pinned-toolchain commit with CLI smoke tests.
2. Review the compiler against every DM-LANG-0.1 conformance example and add any missing tests.
3. Improve diagnostics and parser robustness without changing specified semantics.
4. Then consider modularizing the crate if clear boundaries improve maintainability.
5. Update this file, the handoff, and roadmap with exact evidence.
