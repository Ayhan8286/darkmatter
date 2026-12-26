# Darkmatter — Project State

**Last verified:** 2026-12-26  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** Diagnostics hardening implementation in progress on PR #5  
**Implementation status:** A working Rust compiler and reference interpreter for DM-LANG-0.1 exist. The latest verified GitHub Actions run passed formatting, Clippy, 27 unit tests, 3 conformance integration tests, and CLI smoke checks.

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
- `Cargo.lock` — committed lockfile.
- `rust-toolchain.toml` — pins Rust 1.101.0.
- `src/lib.rs` — lexer, parser, AST, name resolution, typed IR, verifier, interpreter, and 27 unit tests.
- `src/main.rs` — `dm check` and `dm run` CLI.
- `examples/hello.dm` — first executable example.
- `tests/conformance.rs` — spec-driven integration harness.
- `tests/fixtures/` — 10 valid/invalid/runtime conformance source fixtures.
- `.github/workflows/ci.yml` — formatting, Clippy, test, and CLI smoke checks.

The implementation is intentionally a single crate with no third-party dependencies. Split modules/crates only when there is a concrete dependency, testing, or reuse benefit.

## 4. Latest verified CI evidence

**GitHub Actions run #45:**  
https://github.com/Ayhan8286/darkmatter/actions/runs/51923622866

Pinned Rust toolchain: 1.101.0

Results:
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo test --all-targets`: 27 unit tests + 3 integration tests passed; 0 failed.
- CLI smoke checks passed:
  - `cargo run -- check examples/hello.dm`
  - `cargo run --quiet -- run examples/hello.dm` with expected output `42`.

This is the latest verified implementation result at the time of this snapshot.

## 5. Current implementation capabilities

- Tokenizes DM-LANG-0.1 source and retains UTF-8 byte spans.
- Parses the single-entry-function grammar and arithmetic expressions.
- Validates the required `main` entry point.
- Resolves local names sequentially and rejects duplicate, unresolved, and forward references.
- Lowers valid programs to typed i64 IR.
- Independently verifies local slot availability and IR type/slot invariants.
- Interprets verified IR with checked i64 arithmetic.
- Reports compile-time and runtime diagnostic codes.
- CLI can check and run one source file.
- Conformance integration tests execute valid, invalid, and runtime-error fixtures.

## 6. Known limitations and not yet implemented

- The diagnostics-hardening branch adds multi-error reporting and bounded statement-level parser recovery; it is not yet merged or CI-verified.
- No formatter, language server, REPL, project manifest, multi-file compilation, or package manager.
- No native LLVM backend or WebAssembly backend.
- No runtime/SDK beyond the reference interpreter.
- No memory/ownership/GC model, concurrency, async, FFI, macros, generics, or advanced type system.
- No AI-agent runtime or Studio.
- License remains undecided.
- No third-party dependencies are used by the initial compiler crate.

Do not claim support for any feature outside DM-LANG-0.1.

## 7. Tracking issues

- Issue #1: compiler foundation evaluation — closed; core decisions accepted in ADR 0003, backend details intentionally deferred.
- Issue #2: define the first language subset — closed; DM-LANG-0.1 specification committed.
- Issue #3: implement the Rust compiler vertical slice — closed; initial compiler, conformance fixtures, and CI verified.
- Issue #4: harden compiler diagnostics and parser error recovery — active.

## 8. Diagnostics hardening work in progress

Branch: `compiler/diagnostic-recovery`  
Pull request: https://github.com/Ayhan8286/darkmatter/pull/5

Implemented in the PR branch (not yet CI-verified):
- Added `compile_diagnostics`, preserving the existing `compile` single-diagnostic compatibility API.
- Lexer now collects independent invalid-character and out-of-range-literal diagnostics.
- Parser recovers from malformed `let` statements at semicolon, next statement, return, block-close, or EOF boundaries.
- Semantic analysis collects independent errors from separate bindings.
- CLI prints all diagnostics returned by the new API.
- Added explicit implementation limits: 1 MiB source, 65,536 tokens, 128 parenthesis nesting levels, 512 expression nodes, and 64 diagnostics plus a suppression notice.
- Added tests for lexical/syntax/semantic aggregation, unexpected EOF without cascades, duplicate-plus-unresolved errors in one binding, UTF-8 byte spans, diagnostic caps, and resource limits. The branch currently contains 39 unit tests plus the existing 3 integration tests; this is a test inventory, not a passing test result.

**Validation status:** pending. The local environment has no Rust toolchain. GitHub currently reports no Actions runs or commit statuses for the PR head, despite the workflow being configured for pushes and pull requests. Do not treat the prior run #45 as validation of this branch.

## 9. Session log

### 2026-12-26 — DM-LANG-0.1
- Added normative language subset and grammar.
- Defined lexical, syntax, name, type, arithmetic, diagnostic, and source-span rules.

### 2026-12-26 — First compiler implementation
- Added Rust crate, lexer, parser, semantic name resolution, typed IR, IR verifier, reference interpreter, CLI, and example.
- Added 27 unit tests and 3 spec-driven conformance integration tests.
- Added 10 spec fixture programs.
- Pinned Rust 1.101.0 and committed Cargo.lock.
- Added GitHub Actions for formatting, Clippy, tests, and CLI smoke checks.
- GitHub Actions run #45 passed all checks.

## 10. Exact next action

Continue PR #5 and issue #4: https://github.com/Ayhan8286/darkmatter/pull/5 and https://github.com/Ayhan8286/darkmatter/issues/4
1. Obtain a GitHub Actions run for PR #5; if pushes from the connected GitHub integration do not trigger workflows, enable/re-run Actions or trigger the workflow from GitHub.
2. Fix any rustfmt, compiler, Clippy, test, or CLI failures.
3. Review missing-return and malformed-return cases and resource-limit spans.
4. Merge only after all checks pass.
