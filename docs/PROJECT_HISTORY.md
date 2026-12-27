# Darkmatter — Archived Project-State Log

This file preserves the previous chronological project-state record. For current verified facts and next steps, use `docs/PROJECT_STATE.md` and `docs/AI_HANDOFF.md`.

---

# Darkmatter — Project State

**Last verified:** 2026-12-27  
**Repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Current stage:** DM-LANG-0.1 and 0.2 frozen; v0.2 interpreter-backed compiler vertical slice complete; next design milestone tracked by issue #38  
**Implementation status:** DM-LANG-0.1 and 0.2 remain frozen. DM-LANG-0.2 is implemented end-to-end in the Rust-hosted compiler with typed IR, independent verification, and a reference interpreter. PRs #16–#19 delivered the core; PR #20 added parser/IR resource-limit hardening and is merged. PR #21 replaces recursive expression evaluation with an explicit stack and is merged. PR #22 adds semantic/runtime/verifier regression coverage; PR #23 adds the v0.2 conformance matrix; PR #24 closes additional lexical, arithmetic, call-depth, and verifier-limit test gaps. PR #26 implements bounded parser recovery, semantic diagnostic accumulation across functions, diagnostic caps, and malformed-signature span tests; PR #26 is merged and CI run #214 passed formatting, Clippy, tests, and CLI smoke checks. PR #27 adds adversarial typed-IR verifier tests for entry points, duplicate function identity, call arity, slots, and duplicate names; it is merged with CI run #221 green. PR #28 adds exact semantic/runtime diagnostic spans, structural resource-limit spans, and DM9001 suppression-span tests; it is merged with CI run #231 green. PR #29 covers DM1002/DM1003/DM1004 lexical resource spans and PR #30 covers the DM1005 nesting-limit span; both are merged with green CI. PR #31 expands comparison/equality precedence and runtime associativity coverage; it is merged with CI run #249 green. PR #32 and PR #33 complete the current adversarial verifier invariant suite, with CI runs #256 and #259 green. PR #34 verifies compilation-unit-wide expression-node budgets and parameter-inclusive local limits in both parser and verifier; CI #266 passed. PR #35 covers unreachable-function checking, initializer visibility, per-function local-name independence, and conditional-branch syntax; CI #274 passed. PR #36 adds rejection tests for excluded features such as logical operators, mutation, nested functions, function values, and indirect calls; CI #281 passed. PR #37 proves the independent verifier enforces the expression-node budget across functions; CI #287 passed. Main CI run #175 passed after PR #20; PR CI run #177 passed 103 library tests, 7 CLI tests, 3 conformance integration tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0. Main CI run #186 also passed after the session's documentation updates.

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
**Status:** Frozen for v0.1; normative for the defined subset.

The subset defines one `fn main() -> i64`, one UTF-8 source file, ASCII identifiers, decimal integer literals, line comments, immutable `let` bindings, i64 expressions, parentheses, unary negation, arithmetic operators, sequential name visibility, no shadowing, checked arithmetic, division/remainder behavior, diagnostic categories, source spans, and conformance examples.

Features outside the specification are unsupported: multiple functions/modules, parameters, booleans, strings, floats, assignment, mutation, conditionals, loops, generics, heap/memory model, concurrency, async, FFI, macros, ABI, and package system.

## 3. Implemented source tree

- `Cargo.toml` — Rust crate manifest; no third-party dependencies.
- `Cargo.lock` — committed lockfile.
- `rust-toolchain.toml` — pins Rust 1.101.0.
- `src/lib.rs` — lexer, parser, AST, name resolution, typed IR, verifier, interpreter, and 68 compiler unit tests.
- `src/main.rs` — `dm check` and `dm run` CLI, with 3 source-location unit tests.
- `examples/hello.dm` — first executable example.
- `tests/conformance.rs` — spec-driven integration harness.
- `spec/V0.1_CONFORMANCE_MATRIX.md` — normative-rule-to-test mapping.
- `tests/fixtures/` — 10 valid/invalid/runtime conformance source fixtures.
- `.github/workflows/ci.yml` — formatting, Clippy, test, and CLI smoke checks.

The implementation is intentionally a single crate with no third-party dependencies. Split modules/crates only when there is a concrete dependency, testing, or reuse benefit.

## 4. Latest verified CI evidence

**Latest verified CI run #116:**  
https://github.com/Ayhan8286/darkmatter/actions/runs/51927481711

Pinned Rust toolchain: 1.101.0

Results:
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo test --all-targets`: 68 compiler unit tests + 3 CLI unit tests + 3 integration tests passed; 0 failed.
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
- Issue #6: audit and freeze DM-LANG-0.1 against the compiler — closed; PRs #7–#13 merged and spec frozen.
- Issue #14: design DM-LANG v0.2 and a staged self-hosting roadmap — active.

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

## 9. Completed DM-LANG-0.1 conformance audit and freeze

Issue #6: https://github.com/Ayhan8286/darkmatter/issues/6 (closed)

Audit PRs #7–#13 are merged. They added boundary coverage for integer limits, arithmetic traps, associativity, comments/whitespace, Unicode source spans, CLI line/column reporting, runtime/compile diagnostic spans, unsupported syntax, and nested IR verification. A conformance matrix maps normative rules to executable tests.

The IR contract was clarified to match the straight-line v0.1 IR: ordered local definitions plus exactly one return-value field. Missing/duplicate returns and control-flow edges are structurally unrepresentable; the verifier checks type tags and local-slot invariants.

The spec and grammar are marked Frozen for v0.1. CI run #116 passed formatting, Clippy, 68 compiler unit tests, 3 CLI unit tests, 3 conformance integration tests, and CLI smoke checks. The run validates source code at PR #13's head; subsequent changes were documentation/spec freeze records only.

**Freeze records:** `spec/V0.1_LANGUAGE_SPEC.md`, `spec/V0.1_GRAMMAR.ebnf.md`, `spec/V0.1_CONFORMANCE_MATRIX.md`.

Next milestone: plan the next language evolution or bootstrap strategy through explicit design documents/ADRs before adding features. Do not silently change frozen v0.1 semantics.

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

### 2026-12-26 — DM-LANG-0.1 conformance audit and freeze
- Merged PRs #7–#13 covering arithmetic, lexical, diagnostic-span, unsupported-syntax, CLI location, conformance matrix, and IR-contract verification.
- Froze the language spec and grammar; added `spec/V0.1_CONFORMANCE_MATRIX.md`.
- CI run #116 passed formatting, Clippy, 68 compiler unit tests, 3 CLI unit tests, 3 integration tests, and CLI smoke checks.

## 11. Exact next action

DM-LANG-0.1 is frozen. Do not change its syntax or observable semantics without a documented specification revision. The next milestone is issue #14: design DM-LANG v0.2 and a staged self-hosting roadmap. Map the compiler's capability gaps, choose the smallest useful v0.2 feature set, define v0.1 compatibility, and design a verified Rust-hosted-to-DM-LANG bootstrap. Do not implement v0.2 before the proposal is reviewed.
## 12. DM-LANG v0.2 and self-hosting design — proposal drafted

**Tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/14

Non-normative design documents have been added:
- [Capability gap analysis](LANGUAGE_CAPABILITY_GAP_ANALYSIS.md) maps current compiler subsystems to language, standard-library, host-API, and build-system capabilities.
- [DM-LANG-0.2 proposal](../spec/V0.2_PROPOSAL.md) proposes multiple functions, typed parameters/calls, i64/bool, comparisons, conditional expressions, immutable locals, and bounded call-stack semantics.
- [Bootstrap design](BOOTSTRAP_DESIGN.md) defines Rust Stage 0, DM-LANG Stage 1, Stage 2 self-rebuild, trust checks, reproducibility, and host capability boundaries.

**Recommendation:** prioritize language semantics and interpreter execution before native code generation. Keep collections, strings, loops, modules, memory model, and host APIs out of v0.2 pending separate design. v0.2 is not itself the self-hosting milestone.

**Status:** proposal only; no language implementation or normative v0.2 specification has been started. Frozen v0.1 source, semantics, tests, and CI remain unchanged. ADR 0003 remains accepted; no architecture decision was reversed.

**Owner review needed:** approve or revise the proposed v0.2 feature boundary, deferred features, interpreter-first sequencing, and explicit language-version selection before the normative spec and implementation issue are created.
## 13. DM-LANG v0.2 semantic and grammar drafts

Added two explicitly non-normative drafts:
- [Language semantics draft](../spec/V0.2_LANGUAGE_SPEC_DRAFT.md)
- [EBNF grammar draft](../spec/V0.2_GRAMMAR_DRAFT.ebnf.md)

The drafts make function declaration visibility, typed parameters/calls, i64/bool, comparison operators, value-producing if/else expressions, evaluation order, recursion, stack limit, typed IR/verifier invariants, and version selection reviewable. Proposed initial interpreter call-depth limit is 256 frames (DM4004 on exhaustion). Existing v0.1 invocation remains the default; v0.2 requires explicit selection. The drafts do not alter frozen v0.1.

**Status:** awaiting owner review. They are not normative/frozen. Diagnostic-code allocation and resource limits still need finalization. No v0.2 implementation or implementation issue has started.


## 14. DM-LANG-0.2 approved specification (2026-12-26)

**Status:** Owner-approved and frozen. The v0.2 syntax frontend, semantic analysis, typed-IR verifier, reference interpreter, and CLI version dispatch are merged.

Normative documents:
- `spec/V0.2_LANGUAGE_SPEC.md`
- `spec/V0.2_GRAMMAR.ebnf.md`

The earlier `*_DRAFT*` files are superseded pointers only. Do not implement from them.

Approved scope: multiple top-level functions, typed positional parameters and direct calls, recursion/mutual recursion, i64 and bool, immutable locals, comparisons/equality, typed if/else expressions, deterministic left-to-right evaluation, checked inherited i64 arithmetic, and a 256-active-frame call limit (DM4004). v0.1 remains the default during transition; v0.2 requires `--language-version 0.2`. Diagnostic codes and structural resource limits are normative in the spec.

Deferred: loops, mutation, strings, user-defined types, collections, modules/imports, memory management, native code generation, packages, FFI, concurrency, async, and AI-agent runtime.

ADR 0003 remains unchanged: Rust-hosted compiler, Darkmatter-owned typed IR, independent verifier, permanent reference interpreter. No LLVM binding/version selected.

**Next:** implement the interpreter-backed v0.2 vertical slice under issue #15. Preserve the frozen v0.1 corpus. Native code generation is out of scope.


### v0.2 implementation progress

Merged implementation PRs:
- #16 — bounded lexer/parser and source-spanned AST.
- #17 — function collection, name resolution, i64/bool type checking, typed IR, independent verifier.
- #18 — verified reference interpreter, checked arithmetic, lazy conditional branches, direct calls, recursion, 256-frame DM4004 limit.
- #19 — explicit `--language-version 0.1|0.2` CLI selection, preserving v0.1 as the default; v0.2 example and CI smoke tests.

The PR CI runs passed. The latest v0.2 CLI PR run passed formatting, Clippy with warnings denied, 99 library tests, 7 CLI unit tests, 3 conformance integration tests, and CLI smoke tests for default v0.1 plus explicit v0.1/v0.2.

The language is now end-to-end usable through the reference interpreter. Issue #15 remains open for the final normative conformance/resource-safety audit and any missing edge-case tests. Do not mark the milestone complete until that audit is green.


## 15. 2026-12-26 — v0.2 resource-safety audit progress

This section supersedes earlier "next action" statements in this historical document.

**PR #21 merge commit:** `b952fed706a5095dc3b2ecb109a79343f52553be`  
**Latest documentation commit before this correction:** `97b84b5b377d099b230f46cd22d5a2a7c4a5ff6d`  
**PR #20:** https://github.com/Ayhan8286/darkmatter/pull/20 — merged.  
**Main CI run #175:** https://github.com/Ayhan8286/darkmatter/actions/runs/51943326642 — passed formatting, Clippy, all tests, and CLI smoke checks.

PR #20 hardening:
- Enforces complete expression-tree depth, including left-associative chains and depth accumulated across precedence levels.
- Adds independent typed-IR verifier limits for function count, parameters/function, locals/function, expression depth, and total expression nodes.
- Adds regression tests for expression-depth boundaries and malformed oversized IR.
- Does not change valid language semantics or v0.1 behavior.

**PR #21:** https://github.com/Ayhan8286/darkmatter/pull/21 — merged.  
**PR CI run #177:** https://github.com/Ayhan8286/darkmatter/actions/runs/51943480270 — passed formatting, Clippy, 103 library tests, 7 CLI tests, 3 conformance integration tests, and CLI smoke checks.

PR #21 replaces recursive typed-expression evaluation with an explicit heap-backed task/value stack. It preserves left-to-right evaluation, lazy conditional selection, checked arithmetic diagnostics, and the 256-active-function-frame limit. An adversarial test nests 64 call arguments inside recursive frames and confirms the interpreter reaches DM4004 rather than exhausting the host expression stack.

**Issue #15 remains open.** Remaining audit work:
- Complete a line-by-line normative spec-to-test matrix for v0.2.
- Verify every v0.2 diagnostic code, phase, exact source span, accumulation behavior, and 64-plus-suppression cap.
- Add missing edge tests for argument type mismatch, bool inequality, each comparison operator's runtime behavior, malformed calls/signatures/branches in typed IR, and verifier parameter/local/node-count limits.
- Verify malformed/deep IR is rejected without panic and that all interpreter/runtime paths preserve required spans.
- Preserve the complete v0.1 corpus and default CLI behavior.

Do not close issue #15 until these checks are complete and the latest main CI is green. No native backend, loops, mutation, strings, modules, packages, FFI, concurrency, async, or AI-agent runtime is part of this milestone. ADR 0003 remains unchanged.


## 16. 2026-12-26 — v0.2 semantic/verifier coverage and conformance matrix

**PR #22:** https://github.com/Ayhan8286/darkmatter/pull/22 — merged as `772b90cd92a0b5762b1b1602c8e3ade5751f0ef3`.  
**PR CI run #190:** https://github.com/Ayhan8286/darkmatter/actions/runs/51946179341 — passed formatting, Clippy with warnings denied, 108 library tests, 7 CLI tests, 3 integration tests, and CLI smoke checks.

PR #22 adds:
- First- and later-argument type mismatch tests, including exact primary source spans.
- Runtime tests for all ordered comparisons and boolean equality/inequality.
- Independent verifier rejection tests for excessive parameter/local tables, malformed call targets/argument types, inconsistent function return signatures, and malformed conditional conditions/branches.

**PR #23:** https://github.com/Ayhan8286/darkmatter/pull/23 — merged as `11e86e1b70245eb737d3d037db445f7697239efa`.  
**PR CI run #192:** https://github.com/Ayhan8286/darkmatter/actions/runs/51946355462 — passed formatting, Clippy, tests, and CLI smoke checks.

New audit artifact: `spec/V0.2_CONFORMANCE_MATRIX.md`. It maps normative v0.2 requirements to concrete tests and records remaining gaps. It explicitly distinguishes v0.2's separately implemented lexer/parser from the v0.1 test suite.

**Issue #15 remains open.** Highest-priority remaining gaps:
- v0.2-specific UTF-8/CRLF/tab/comment and malformed lexical/source-span tests.
- Diagnostic accumulation and exact 64 diagnostics plus DM9001 suppression behaviour across v0.2 compilation.
- Inherited arithmetic edge cases in the v0.2 interpreter (especially min-i64 divided/remaindered by -1, subtraction/multiplication overflow, and signed quotient/remainder).
- Exact successful call-depth boundary test.
- Independent verifier total-expression-node limit and remaining malformed-IR invariants.
- Full exact diagnostic code/phase/primary-span matrix.

Do not close issue #15 or begin native code generation until the matrix gaps are resolved with tests or an explicit owner-approved specification clarification.


## 17. 2026-12-26 — v0.2 lexical/runtime/resource edge cases

**PR #24:** https://github.com/Ayhan8286/darkmatter/pull/24 — merged as `35d8a484fabed596d2892e3836e226ec538ac8db`.  
**PR CI run #200:** https://github.com/Ayhan8286/darkmatter/actions/runs/51946777706 — passed formatting, Clippy with warnings denied, 113 library tests, 7 CLI tests, 3 integration tests, and CLI smoke checks.

Added v0.2-specific coverage:
- UTF-8 byte spans for invalid non-ASCII source characters; CRLF, tabs, and Unicode line comments.
- Lexical diagnostic cap: exactly 64 lexical diagnostics plus one DM9001 suppression notice.
- Inherited checked-i64 cases: min-i64 divided/remaindered by -1, subtraction and multiplication overflow, and signed quotient/remainder.
- Exact 256-active-frame successful boundary and failure on the next call.
- Independent typed-IR total expression-node limit rejection while staying within expression-depth limits.

The matrix `spec/V0.2_CONFORMANCE_MATRIX.md` has been updated. Issue #15 remains open. Remaining highest-priority gap is bounded parser/semantic diagnostic accumulation under the frozen 64 + DM9001 contract, followed by malformed parser-input/span coverage and remaining malformed-IR invariants.


## 18. 2026-12-27 — v0.2 parser and semantic diagnostics hardened

PR #26 is merged. It completes the bounded diagnostic-accumulation work that was the highest-priority gap in the v0.2 conformance matrix.

- Parser recovery synchronizes at top-level `fn` declarations and reports multiple independent malformed-function diagnostics.
- Parser recovery counts every function declaration, including malformed declarations, against the 256-function limit.
- Semantic analysis accumulates independent errors across functions instead of stopping at the first invalid function.
- To avoid cascades from invalid local state, semantic analysis reports at most the first semantic error per function.
- Parser and semantic diagnostic collection obey the 64-diagnostic limit plus one `DM9001` suppression notice.
- Added exact primary-span tests for malformed function names, parameter syntax/types, return signatures, missing semicolons, and missing return statements.
- Added independent parser/semantic accumulation and suppression-cap tests.
- The malformed-syntax span tests from PR #25 were folded into PR #26; PR #25 was closed as superseded.
- CI run #214 passed formatting, Clippy, the complete Rust test suite, and CLI smoke checks on Rust 1.101.0.

**Issue #15 remains open.** Next: continue the remaining spec-to-test audit, especially the exact diagnostic code/phase/span matrix and adversarial malformed typed-IR invariants. Preserve frozen v0.1 and v0.2 specifications; do not begin native code generation.


## 19. 2026-12-27 — malformed typed-IR verifier invariants covered

PR #27 is merged: https://github.com/Ayhan8286/darkmatter/pull/27

Added independent verifier regression tests for:
- Invalid entry-function index and invalid required `main() -> i64` signature.
- Duplicate function identity.
- Malformed call argument count.
- Corrupted parameter and local slots.
- Duplicate parameter/local names in typed IR.

CI run #221 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.

The conformance matrix now marks these specific verifier invariants covered. Issue #15 remains open. Continue the remaining exact diagnostic code/phase/primary-span audit and add malformed-IR cases for any verifier branches not yet independently exercised. Do not close issue #15 or begin native code generation until every remaining matrix gap is resolved.


## 20. 2026-12-27 — diagnostic code and primary-span coverage expanded

PR #28 is merged: https://github.com/Ayhan8286/darkmatter/pull/28

- Added table-driven exact primary-span assertions for semantic diagnostics DM3001, DM3002, DM3003, DM3005, DM3006, DM3007, DM3008, and DM3009.
- Added runtime operator-span tests for DM4001, DM4002, and DM4003.
- Added a DM5001 test proving refusal of tampered typed IR points to the entry expression.
- Added exact span assertions for function-count, parameter-count, local-count, and expression-node DM1005 limits.
- Reworked expression-node limit coverage to use a balanced tree exceeding the 16,384-node budget without first hitting the depth limit.
- Added primary-span assertions for DM9001 suppression notices in lexical, parser, and semantic phases.
- CI run #231 passed 126 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

The diagnostic matrix now records exact spans for most v0.2 diagnostic families. Remaining precise-span gaps: DM1002 (integer literal range), DM1003 (source byte limit), and DM1004 (token limit). DM3004 is reserved and not emitted by v0.2. Issue #15 remains open.


## 21. 2026-12-27 — all emitted v0.2 diagnostic primary spans covered

PR #29: https://github.com/Ayhan8286/darkmatter/pull/29  
PR #30: https://github.com/Ayhan8286/darkmatter/pull/30

- PR #29 adds exact source spans for DM1002 out-of-range integer literals, DM1003 oversized source files, and DM1004 token-limit overflow. CI run #238 passed 127 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #30 asserts the exact opening-parenthesis span for DM1005 expression-nesting overflow. CI run #240 passed formatting, Clippy, the full test suite, and CLI smoke checks.
- The conformance matrix now marks code/phase/primary-span coverage complete for all diagnostics emitted by v0.2: DM1001–DM1005, DM2001–DM2002, DM3001–DM3003 and DM3005–DM3009, DM4001–DM4004, DM5001, and DM9001. DM3004 is reserved and not emitted by v0.2.

**Issue #15 remains open.** Continue auditing the remaining semantic/runtime edge cases and malformed-IR/verifier paths. Do not close the milestone solely because diagnostic-span coverage is complete.


## 22. 2026-12-27 — comparison precedence and associativity audit

PR #31 is merged: https://github.com/Ayhan8286/darkmatter/pull/31

- Made parser non-associativity tracking explicit per precedence level.
- Added mixed-level equality/comparison chain rejection tests, while preserving valid mixed-precedence forms and parenthesized grouping.
- Added runtime assertions for reverse mixed-precedence evaluation and arithmetic left associativity.
- CI run #249 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.
- Updated the conformance matrix. The typed-IR verifier's total expression-node limit is marked covered by its direct-IR test.
- The conditional-condition-once requirement is documented as unobservable to callers under v0.2's pure, side-effect-free expression model; the interpreter evaluates the condition once and schedules one selected branch.

Issue #15 remains open. The remaining substantive gap is completing adversarial verifier coverage for any invariants not yet independently mutated (especially malformed local type tables and operator operand tags), then final line-by-line matrix review.


## 23. 2026-12-27 — current typed-IR verifier invariants covered

PR #32: https://github.com/Ayhan8286/darkmatter/pull/32  
PR #33: https://github.com/Ayhan8286/darkmatter/pull/33

- PR #32 adds independent rejection tests for empty programs, malformed local type-table length, invalid unary negation operands, invalid arithmetic operands, invalid ordered-comparison operands, mismatched equality operands, and local initializer type/table tampering. CI #256 passed 132 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #33 adds direct coverage for a non-entry function's declared return type disagreeing with its verified return expression. CI #259 passed 133 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- The conformance matrix now marks the current verifier's malformed/deep IR invariant suite covered. Future verifier branches must add matching adversarial tests.

Issue #15 remains open for final end-to-end conformance review and any remaining language/runtime edge cases. No native backend work yet.


## 24. 2026-12-27 — compilation-unit resource budgets verified

PR #34 is merged: https://github.com/Ayhan8286/darkmatter/pull/34

- Added a parser test where two individually valid balanced expressions exceed the shared 16,384-node budget only when combined across functions.
- Added parser coverage proving parameters count toward the per-function 4,096 local-binding budget.
- Added independent verifier coverage proving parameter slots count toward the total local limit.
- CI run #266 passed 136 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

Issue #15 remains open for the final end-to-end review of the frozen v0.2 contract and explicit v0.1 compatibility evidence.


## 25. 2026-12-27 — function scope and conditional branch syntax covered

PR #35 is merged: https://github.com/Ayhan8286/darkmatter/pull/35

- Added proof that every function is type-checked, including one unreachable from main.
- Added positive tests for local names being independent across functions and parameters being visible in local initializers.
- Added a negative test proving a local is not visible in its own initializer.
- Added syntax rejection tests for conditional branches containing let, return, or more than one expression.
- CI run #274 passed 138 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

Issue #15 remains open for the final compatibility and non-goal audit.


## 26. 2026-12-27 — v0.2 excluded-feature rejection covered

PR #36 is merged: https://github.com/Ayhan8286/darkmatter/pull/36

Added negative tests proving v0.2 rejects:
- Logical `&&` and `||`.
- Nested function declarations.
- Assignment/mutation statements.
- Function names used as first-class values.
- Indirect calls through parenthesized function names.

Duplicate/overloaded function names remain rejected by the unique function-name rule (DM3005). CI run #281 passed 139 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

Issue #15's final full-contract and v0.1 compatibility review is complete; CI #292 is green and issue #15 is closed.


## 27. 2026-12-27 — verifier compilation-unit node budget proven

PR #37 is merged: https://github.com/Ayhan8286/darkmatter/pull/37

- Constructed a balanced 16,383-node expression tree and verified it succeeds when used by one function.
- Reused the same individually valid tree in a second function and verified the independent typed-IR verifier rejects the combined compilation-unit total.
- CI run #287 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

The conformance matrix now explicitly covers both parser and independent-verifier expression-node budgets across multiple functions. Issue #15 remains open for final audit and closure review.


## 28. 2026-12-27 — DM-LANG v0.2 interpreter-backed vertical slice complete

Issue #15 is complete and closed: https://github.com/Ayhan8286/darkmatter/issues/15

Final audit:
- Every normative v0.2 language rule, diagnostic code/phase/primary span, and resource limit is mapped to passing regression/conformance tests in spec/V0.2_CONFORMANCE_MATRIX.md.
- Parser and independent verifier both have explicit compilation-unit-wide expression-node budget tests across multiple functions.
- Function/local scope, unreachable-function checking, conditional branch syntax/laziness, evaluation order, arithmetic semantics, recursion, and call-depth boundaries are covered.
- Excluded features (logical operators, mutation, nested functions, function values, indirect calls, and overloading) remain rejected/not implemented.
- v0.1 conformance corpus tests/conformance.rs is unchanged. PR #16 only added the v0.2 module export to src/lib.rs; v0.1 compiler semantics remain unchanged. The CLI still defaults to v0.1.
- Final main-branch CI run #292 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.

**Next project phase:** do not automatically start native code generation or expand language syntax. Create a separate design issue to evaluate the next staged milestone against the bootstrap roadmap and ADR 0003. Rust remains the compiler host; DM-LANG remains Darkmatter's own language.


## 17. 2026-12-27 — next language design milestone opened

- Created design-only issue #38: https://github.com/Ayhan8286/darkmatter/issues/38
- The issue investigates the next coherent DM-LANG increment after v0.2: records, enums, arrays/vectors/slices, iteration, structured errors, and the memory/resource model those features require.
- The high-level v0.3 direction was approved by the project owner on 2026-12-28; detailed semantics remain provisional and no implementation has started.
- v0.1 and v0.2 remain frozen. ADR 0003 remains accepted. Native code generation, LLVM selection, MLIR, and self-hosting remain separate future decisions.
- Latest main verification recorded: CI run #296 passed after the documentation updates, following the completed v0.2 implementation (140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy with warnings denied, and CLI smoke checks).
- Next exact action: work through issue #38 as a design review, then ask the owner to approve or revise the proposed next-version scope before writing a normative spec.


## 12. 2026-12-28 — v0.3 direction approved; semantic drafts prepared

- The project owner approved the high-level bounded structured-data direction on 2026-12-28.
- PR #40 contains the non-normative design proposal plus review drafts: `spec/V0.3_LANGUAGE_SPEC_DRAFT.md` and `spec/V0.3_GRAMMAR_DRAFT.ebnf.md`.
- Recommended scope: records, tagged variants, exhaustive match, fixed-size arrays, explicit var locals with restricted assignment, while loops with deterministic fuel, and ordinary user-defined result/error variants.
- Exact aggregate layout/copy/storage limits, fuel charge table/default, diagnostic codes/spans, and assignment evaluation order remain freeze gates. No v0.3 implementation has started or been approved.
- v0.1/v0.2 remain frozen. ADR 0003 remains accepted. No native backend, LLVM/MLIR selection, or self-hosting work is authorized by this milestone.
- PR #39 handoff-documentation CI run #303 passed. PR #40 CI run #305 was queued/in progress at last check; do not claim it passed until confirmed.

**Current exact next action:** review the v0.3 semantic and grammar drafts in PR #40. Resolve the explicit freeze gates, then freeze the normative spec and open a separate implementation issue only after owner approval.


## 13. v0.3 resource-model and conformance research

- Source review confirmed the v0.2 limits in src/v02.rs and spec/V0.2_LANGUAGE_SPEC.md: 1 MiB source, 65,536 tokens, 128 nesting, 256 functions, 64 parameters/function, 4,096 locals/function, 16,384 expression nodes, 64 diagnostics + DM9001, and 256 active frames. These remain frozen for v0.2.
- The v0.2 typed IR uses primitive i64/bool values; its verifier checks expression typing/slots/depth/nodes, and its interpreter uses an explicit expression task/value stack with a 256-frame call limit.
- PR #40 now also contains docs/V0.3_RESOURCE_MODEL_RESEARCH.md and spec/V0.3_CONFORMANCE_MATRIX_DRAFT.md.
- Issue #41 tracks deriving aggregate layout, storage budgets, and deterministic fuel. It is design/research only; no v0.3 implementation is authorized.
- Resource model recommendation: canonical Darkmatter logical layout independent of Rust layout; reject recursive by-value aggregate cycles; checked size arithmetic; preflight allocation/copy; deterministic abstract-machine fuel; verifier recomputes layouts, storage, mutability provenance, and fuel points.
- Exact numeric limits remain unselected until a representation and worst-case memory formulas are tested.

**Next exact action:** resolve the representation and resource model in issue #41, then revise the v0.3 spec and conformance matrix for owner review.
