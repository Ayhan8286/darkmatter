# Darkmatter — Project State

**Last verified:** 2026-12-26  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** DM-LANG-0.1 conformance audit in progress; three audit PRs merged  
**Implementation status:** A working Rust compiler and reference interpreter for DM-LANG-0.1 exist. Diagnostics hardening is merged. Conformance audit PRs #7–#9 are merged. Latest verified audit CI run #91 passed formatting, Clippy, 58 compiler unit tests, 3 CLI location tests, 3 conformance integration tests, and CLI smoke checks on Rust 1.101.0.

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
**Status:** Draft for implementation; normative for the defined v0.1 subset. Conformance audit is underway; not yet frozen.

The subset defines one `fn main() -> i64`, one UTF-8 source file, ASCII identifiers, decimal integer literals, line comments, immutable `let` bindings, i64 expressions, parentheses, unary negation, arithmetic operators, sequential name visibility, no shadowing, checked arithmetic, division/remainder behavior, diagnostic categories, source spans, and conformance examples.

Features outside the specification are unsupported: multiple functions/modules, parameters, booleans, strings, floats, assignment, mutation, conditionals, loops, generics, heap/memory model, concurrency, async, FFI, macros, ABI, and package system.

## 3. Implemented source tree

- `Cargo.toml` — Rust crate manifest; no third-party dependencies.
- `Cargo.lock` — committed lockfile.
- `rust-toolchain.toml` — pins Rust 1.101.0.
- `src/lib.rs` — lexer, parser, AST, name resolution, typed IR, verifier, interpreter, and 58 compiler unit tests.
- `src/main.rs` — `dm check` and `dm run` CLI, with 3 source-location unit tests.
- `examples/hello.dm` — first executable example.
- `tests/conformance.rs` — spec-driven integration harness.
- `tests/fixtures/` — 10 valid/invalid/runtime conformance source fixtures.
- `.github/workflows/ci.yml` — formatting, Clippy, test, and CLI smoke checks.

The implementation is intentionally a single crate with no third-party dependencies. Split modules/crates only when there is a concrete dependency, testing, or reuse benefit.

## 4. Latest verified CI evidence

**Latest audit CI run #91:**  
https://github.com/Ayhan8286/darkmatter/actions/runs/51926667406

Pinned Rust toolchain: 1.101.0

Results:
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo test --all-targets`: 58 compiler unit tests + 3 CLI unit tests + 3 integration tests passed; 0 failed.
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

- The v0.1 compiler has no native code-generation backend; programs execute through the reference interpreter.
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
- Issue #4: harden compiler diagnostics and parser error recovery — closed; PR #5 merged and CI run #87 passed.
- Issue #6: audit and freeze DM-LANG-0.1 against the compiler — active; PRs #7, #8, and #9 merged with passing CI.

## 8. Completed diagnostics hardening

**PR #5:** https://github.com/Ayhan8286/darkmatter/pull/5  
**Merge commit:** ad6e7daf94d83d28ddf4373f031a468e5e71bbe2  
**CI run #87:** https://github.com/Ayhan8286/darkmatter/actions/runs/51925792822

Implemented and merged:
- Added compile_diagnostics, preserving the existing compile single-diagnostic compatibility API.
- Lexer collects independent invalid-character and out-of-range-literal diagnostics.
- Parser recovers from malformed let statements at safe statement boundaries.
- Semantic analysis collects independent errors and avoids a false unresolved-name cascade after an invalid initializer.
- CLI prints all collected diagnostics.
- Added resource limits: 1 MiB source, 65,536 tokens, 128 parenthesis nesting levels, 512 expression nodes, and 64 diagnostics plus one suppression notice.
- Added regression coverage for lexical/syntax/semantic aggregation, unexpected EOF, UTF-8 byte spans, diagnostic caps, and resource limits.

**Verified CI results:** formatting passed; Clippy passed with warnings denied; 40 unit tests and 3 conformance integration tests passed; CLI smoke checks passed.

## 9. Active task — DM-LANG-0.1 conformance audit

Issue #6: https://github.com/Ayhan8286/darkmatter/issues/6

PR #7 added core conformance tests (50 compiler unit tests). PR #8 added arithmetic/lexical edge cases (58 compiler unit tests). PR #9 added three CLI source-location tests. CI run #91 passed all checks: formatting, Clippy, 58 compiler unit tests, 3 CLI unit tests, 3 conformance integration tests, and CLI smoke checks. Continue auditing diagnostic codes/spans and unsupported syntax, then freeze the v0.1 subset only when every normative rule is covered. Do not add new language features or begin native backend work during this task.

AI_CONTEXT.md, AGENTS.md, the accepted ADRs, and the language specification remain authoritative for project direction and semantics.

## 10. Session log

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

### 2026-12-26 — Diagnostics hardening
- Merged PR #5 after CI run #87 passed formatting, Clippy, 40 unit tests, 3 integration tests, and CLI smoke checks.
- Added multi-diagnostic API, bounded parser recovery, resource limits, and regression tests.

### 2026-12-26 — DM-LANG-0.1 conformance audit
- Merged PR #7 (50 compiler unit tests), PR #8 (58 compiler unit tests), and PR #9 (3 CLI source-location tests).
- Latest audit CI run #91 passed formatting, Clippy, 58 compiler unit tests, 3 CLI unit tests, 3 conformance integration tests, and CLI smoke checks.

## 11. Exact next action

Continue issue #6: https://github.com/Ayhan8286/darkmatter/issues/6
1. Finish a rule-by-rule audit of diagnostic codes, source locations, and unsupported syntax.
2. Add any missing direct conformance cases and fix discrepancies.
3. Confirm the full corpus maps to every normative rule.
4. Freeze the v0.1 spec only after the complete audit passes CI.
