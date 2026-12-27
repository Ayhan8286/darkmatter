# Darkmatter — Canonical AI Project Context

> **Read this file before doing any work on Darkmatter.** Then read `AGENTS.md`, `docs/PROJECT_STATE.md`, and `docs/AI_HANDOFF.md`. Inspect the live repository before acting.

**Canonical repository:** https://github.com/Ayhan8286/darkmatter  
**Default branch:** `main`  
**Project name:** Darkmatter  
**Product definition:** An AI-native universal software ecosystem.  
**Current stage:** DM-LANG-0.1 and v0.2 specifications are frozen; the v0.2 compiler/interpreter vertical slice is complete. PRs #16–#37 are merged. Issue #15 is closed after the full conformance and v0.1 compatibility audit; main CI run #296 passed after final documentation updates. The active milestone is issue #38: refine the owner-approved bounded structured-data direction into exact language semantics, grammar, IR/verifier rules, and resource contracts. The high-level v0.3 direction was approved by the project owner on 2026-12-28; detailed semantics remain provisional and no implementation has started.  
**Context version:** 1.0  
**Last reviewed:** 2026-12-27

---

## 1. Mission

Build a coherent software ecosystem in which humans and AI agents can specify, build, verify, run, and evolve reliable software across multiple platforms—while preserving human control, security, performance, and understandable engineering.

Darkmatter is **an ecosystem, not merely a programming language, compiler, AI coding assistant, or IDE**. The language and compiler are foundational parts of a larger system.

## 2. Product vision

The long-term ecosystem is expected to include:

1. **Blueprint / project model:** structured, versioned project intent, requirements, constraints, modules, targets, dependencies, capabilities, and verification expectations.
2. **Core language:** readable, precise, statically typed language with explicitly specified semantics.
3. **Compiler:** frontend, semantic analysis, type/effect checking, intermediate representations, optimization, and target backends.
4. **Runtime and SDK:** safe, well-defined platform capabilities and APIs.
5. **Intelligence layer:** AI-agent orchestration, project understanding, planning, code changes, verification, and collaboration.
6. **Studio and CLI:** human-led and agent-assisted development tools.
7. **Package/build system:** dependency management, reproducible builds, integrity, signing, provenance, and supply-chain security.
8. **Platform integrations:** staged support for web, mobile, desktop, backend, cloud, automation, systems, and AI/ML workloads.

This is a long-term direction, not a claim that these components already exist.

## 3. Strategic priorities

The project's competitive priorities are:
- AI-native development and safe agent usability from the foundations.
- Broad platform reach through deliberate architecture and staged backends.
- Performance, security, reliability, and developer experience.
- Human oversight, inspectable changes, and explicit permissions.
- Strong interoperability with mature existing ecosystems.

## 4. Non-negotiable engineering principles

- **No disposable foundations:** do not build a production compiler in a temporary language or stack with the intention of rewriting it.
- **No casual technology switching:** major changes require evidence and a superseding ADR.
- **Specification before implementation assumptions:** language semantics and subsystem contracts must be explicit.
- **Evidence over hype:** use official documentation, reproducible experiments, tests, and benchmarks.
- **Human control:** agents must be permissioned, auditable, and reviewable.
- **Security by design:** treat inputs, packages, build scripts, plugins, and agent outputs as untrusted.
- **Correctness is testable:** tests, conformance suites, fuzzing, static checks, and CI grow with the implementation.
- **Interoperability first where sensible:** do not rebuild mature infrastructure without a clear reason.
- **Honest status:** never claim implementation, compatibility, performance, safety, or verification without evidence.
- **Small complete milestones:** keep the scope narrow without making the architecture disposable.

## 5. Architecture model

Intended conceptual flow:

```text
Human intent
    ↓
Structured project Blueprint
    ↓
Human + AI planning and implementation
    ↓
Darkmatter source + project graph
    ↓
Parsing, semantic checks, types, effects, capabilities
    ↓
Typed intermediate representation
    ↓
Verification, optimization, lowering
    ↓
Target backend / runtime
    ↓
Build artifact, deployment, observability, iteration
```

Logical layers and boundaries are described in `docs/ARCHITECTURE.md`.

## 6. Technology decisions: current status

The compiler implementation foundation is accepted in ADR 0003:
- Rust for compiler and core developer tooling.
- Darkmatter-owned typed semantic IR.
- Permanent reference interpreter over verified IR.
- Backend-neutral boundary for future code generation.
- LLVM is the leading native backend candidate, but binding/version and implementation are not selected.
- MLIR is deferred until concrete tensor/dataflow or heterogeneous-compute requirements justify it.

See `decisions/0003-rust-compiler-core-and-semantic-ir.md` and `docs/TECHNOLOGY_DECISION_BRIEF.md`. Do not casually reopen accepted choices; a reversal requires new evidence and a superseding ADR.

### Compiler implementation language vs. Darkmatter language

Rust is the implementation language used to build the compiler and core developer tools. It is not the source language being designed for Darkmatter users. **DM-LANG is Darkmatter's own language**, with its own syntax, grammar, semantics, type system, and Darkmatter-owned typed IR. The current Rust compiler is an implementation vehicle for executing that specification; DM-LANG must not become a Rust wrapper or merely Rust syntax under another name. Future bootstrapping/self-hosting is a separate milestone and must be justified by a staged plan rather than assumed to be available now.

## 7. Language design status

The first normative subset is specified in `spec/V0.1_LANGUAGE_SPEC.md` (DM-LANG-0.1). Its grammar extract is `spec/V0.1_GRAMMAR.ebnf.md`.

The v0.1 subset defines one `main` function, immutable local `let` bindings, `i64`, integer arithmetic, and a terminal return. It defines lexical rules, grammar, precedence, static name rules, checked arithmetic, division/remainder behavior, diagnostics, source spans, typed IR expectations, and conformance examples.

This is a narrow draft for implementation, not the complete future Darkmatter language. The memory/resource model, mutability beyond immutable locals, generics, effects, errors beyond v0.1 runtime traps, concurrency, modules, FFI, and ABI remain open or deferred. Do not infer support for features outside the specification.

## 8. First milestone

**Implementation status update:** The first Rust compiler vertical slice and diagnostics hardening are implemented and merged. The DM-LANG-0.1 conformance audit is complete: PRs #7–#13 are merged, the language spec and grammar are frozen, and `spec/V0.1_CONFORMANCE_MATRIX.md` maps normative areas to tests. CI run #116 passed formatting, Clippy, 68 compiler unit tests, 3 CLI source-location unit tests, 3 conformance integration tests, and CLI smoke checks on pinned Rust 1.101.0. Issue #6 is closed.

The v0.1 implementation goal is a narrow but real end-to-end vertical slice using the accepted Rust foundation and the normative DM-LANG-0.1 subset:

1. Single UTF-8 source file.
2. Lexer and parser with source spans.
3. Name resolution and semantic validation.
4. Darkmatter typed IR and independent verifier.
5. Reference interpreter with checked i64 arithmetic.
6. Minimal CLI for checking and running.
7. Useful compile-time and runtime diagnostics.
8. Positive, negative, edge-case, and end-to-end tests.
9. Reproducible build and CI.

Do not attempt all platforms, a complete IDE, a production package registry, or autonomous AI development in v0.1.

## 9. Source-of-truth hierarchy

When information conflicts, use this order:
1. Current source code, tests, and actual CI/build results for implemented behavior.
2. Accepted ADRs for architectural decisions.
3. Current specifications for intended language behavior.
4. `docs/PROJECT_STATE.md` and `docs/AI_HANDOFF.md` for current status and next steps.
5. Roadmap and requirements for planned work.
6. Draft architecture and design proposals.
7. Old chat history, model memory, generated summaries, and assumptions.

If two authoritative sources conflict, stop and reconcile the conflict explicitly. Do not silently pick whichever is convenient.

## 10. Required operating procedure for every AI

Before coding:
- Read `AGENTS.md`, this file, `docs/PROJECT_STATE.md`, and `docs/AI_HANDOFF.md`.
- Inspect repository tree, branch, recent commits, issues, tests, and actual implementation.
- Confirm whether another agent has changed the project since the last handoff.
- Select the next task based on the current state, not an old plan.
- State acceptance criteria and implement carefully.

Before finishing:
- Run relevant checks and report exact results.
- Update project state, handoff, roadmap, and ADRs as appropriate.
- Include commit/PR/issue links.
- Record what is not done and the exact next action.

## 10A. Next active milestone

Issue #14: https://github.com/Ayhan8286/darkmatter/issues/14

Design DM-LANG v0.2 and a staged self-hosting roadmap before implementation. Map compiler capability gaps, choose a minimal coherent feature set, define frozen-v0.1 compatibility, and plan a verifiable Rust-hosted-to-DM-LANG bootstrap. Do not change frozen v0.1 semantics or casually reverse ADR 0003.

## 11. Owner communication

The project owner wants Darkmatter built proactively and coherently, not trapped in endless planning. Explain technical choices in plain language, recommend a clear path, and do useful work when requirements are clear. Be honest about uncertainty and ask only for decisions that genuinely need owner input.

## 12. Current canonical documents

- `AGENTS.md` — mandatory working instructions for AI and human contributors.
- `docs/PROJECT_STATE.md` — current verified project state.
- `docs/AI_HANDOFF.md` — session-to-session handoff and next action.
- `docs/SESSION_STARTER_PROMPT.md` — copy/paste prompt for a new AI chat/model.
- `docs/ARCHITECTURE.md` — architecture overview.
- `docs/REQUIREMENTS.md` — initial requirements baseline.
- `docs/TECHNOLOGY_EVALUATION.md` — technology decision method.
- `spec/LANGUAGE_DESIGN.md` — language principles and open questions.
- `spec/V0.1_LANGUAGE_SPEC.md` — normative DM-LANG-0.1 subset.
- `spec/V0.1_GRAMMAR.ebnf.md` — grammar extract.
- `roadmap/V0.1.md` — milestone plan.
- `decisions/` — accepted and proposed ADRs.

**If this context file becomes stale, update it as part of the handoff. The live repository always wins over this snapshot.**

## 11. Accepted compiler foundation (ADR 0003)

The compiler and core developer tooling use Rust. Darkmatter owns a typed semantic IR. A permanent reference interpreter executes verified IR and serves as the semantic oracle for future backends. Code generation is isolated behind backend interfaces. LLVM is the leading native-backend candidate, but no LLVM binding/version has been selected. MLIR is deferred until concrete tensor/dataflow or heterogeneous-compute requirements justify it.

Authoritative documents: decisions/0003-rust-compiler-core-and-semantic-ir.md, docs/TECHNOLOGY_DECISION_BRIEF.md, and docs/COMPILER_BLUEPRINT.md.

These decisions do not finalize source grammar, type system, memory/resource model, concurrency model, ABI, or target support.
## 10B. DM-LANG v0.2 and bootstrap proposal status

Issue #14 has three non-normative design documents:
- docs/LANGUAGE_CAPABILITY_GAP_ANALYSIS.md
- spec/V0.2_PROPOSAL.md
- docs/BOOTSTRAP_DESIGN.md

Current recommendation: make v0.2 a small interpreter-backed language expansion with multiple functions, typed parameters/calls, i64/bool, comparisons, conditional expressions, immutable locals, and bounded call-stack semantics. Defer collections, strings, loops, modules, memory management, and host APIs to later design stages. Preserve v0.1 through explicit language-version selection. Keep Rust as Stage 0 and permanent reference implementation; Stage 1 is a future compiler written in DM-LANG, and Stage 2 is its self-rebuild.

These documents are proposals, not accepted language semantics. Do not implement until owner review and a normative v0.2 specification. ADR 0003 remains accepted; no architecture decision has changed.
## 10C. v0.2 semantic and grammar drafts

The initial design is expanded into review drafts:
- spec/V0.2_LANGUAGE_SPEC_DRAFT.md
- spec/V0.2_GRAMMAR_DRAFT.ebnf.md

These documents are not normative or frozen. They propose multi-function typed programs, i64/bool, comparisons, if/else value expressions, bounded recursion, and explicit language-version selection. Rust remains the compiler host under ADR 0003; the interpreter is the first execution target. v0.1 remains frozen and the default during transition. Owner review is required before implementation.


## 10D. DM-LANG v0.2 approved and frozen (2026-12-26)

The owner approved the complete v0.2 design. Normative frozen documents: `spec/V0.2_LANGUAGE_SPEC.md` and `spec/V0.2_GRAMMAR.ebnf.md`. Prior `*_DRAFT*` files are superseded pointers only.

Approved scope: multiple functions, typed parameters/direct calls, i64/bool, comparisons/equality, typed conditional expressions, immutable locals, deterministic left-to-right evaluation, recursion bounded to 256 frames, explicit version selection (v0.1 remains default; v0.2 requires `--language-version 0.2`), and specified diagnostic codes/resource limits.

Implementation is tracked in issue #15. No v0.2 implementation is complete yet. Preserve the v0.1 corpus and frozen semantics. Continue using Rust, Darkmatter-owned typed IR, independent verification, and the permanent reference interpreter under ADR 0003. No native backend or AI runtime belongs in this milestone.


## 10E. DM-LANG v0.2 implementation core merged (2026-12-26)

Implementation PRs #16–#19 are merged. The Rust-hosted compiler now includes a v0.2 lexer/parser/AST, multi-function and parameter resolution, i64/bool type checking, a Darkmatter-owned typed IR with independent verifier, a reference interpreter with checked arithmetic/calls/conditionals/recursion and a 256-active-frame limit, and CLI version selection.

CLI behaviour: v0.1 remains the default; explicit versions use `--language-version 0.1` or `--language-version 0.2` for both `dm check` and `dm run`.

The latest PR CI passed formatting, Clippy, 99 library tests, 7 CLI tests, 3 conformance integration tests, and CLI smoke tests. Issue #15 remains open for a final normative conformance/resource-safety audit. Next focus: verifier limits, adversarial/deep IR safety, diagnostic accumulation/caps and precise spans, and remaining semantic/runtime edge cases. Do not begin native code generation or deferred language features before this audit is complete.


## 10F. Latest v0.2 resource-safety audit state (2026-12-26)

This section supersedes the earlier 10A–10E "next task" notes.

- Issue #14 (design) is complete and closed.
- Issue #15 (v0.2 implementation plus final conformance/resource-safety audit) remains open.
- PR #20 is merged. It enforces complete expression-tree depth and independent typed-IR structural limits (functions, parameters, locals, expression depth, total expression nodes). Main CI run #175 passed.
- PR #21 is merged. It replaces recursive typed-expression evaluation with an explicit heap-backed task/value stack, preserving evaluation order, lazy if branches, runtime errors, and the 256-active-frame call limit. PR CI run #177 passed 103 library tests, 7 CLI tests, 3 integration tests, formatting, Clippy, and CLI smoke checks.
- PR #21 merge commit: `b952fed706a5095dc3b2ecb109a79343f52553be`. Documentation updates after that commit are recorded separately.
- Frozen v0.2 contracts remain in `spec/V0.2_LANGUAGE_SPEC.md` and `spec/V0.2_GRAMMAR.ebnf.md`. Do not treat `*_DRAFT*` files as normative.
- Preserve frozen v0.1 and its default CLI selection. No native backend or deferred language features in this milestone.
- Remaining: finish spec-to-test coverage for all diagnostics/spans/accumulation caps, semantic/runtime edge cases, malformed typed IR signatures/calls/branches, verifier parameter/local/node limits, and confirm latest main CI before closing issue #15.
- ADR 0003 remains accepted: Rust compiler host, Darkmatter-owned typed IR, independent verifier, permanent reference interpreter. No LLVM binding/version selected.

Always inspect the live repository, active design issue #38, relevant open PRs, and latest CI before continuing. The local container lacks Rust/Cargo; do not claim local Rust tests.


## 10G. v0.2 conformance matrix and test expansion (2026-12-26)

- PR #22 merged as `772b90cd92a0b5762b1b1602c8e3ade5751f0ef3`; CI run #190 passed 108 library tests, 7 CLI tests, 3 integration tests, formatting, Clippy, and CLI smoke checks.
- Added exact-span tests for first/later function argument type mismatches; runtime coverage for all ordered comparisons and boolean equality/inequality; and independent verifier rejection tests for parameter/local resource limits, malformed call targets/argument types, function return signature mismatch, and conditional type invariants.
- PR #23 merged as `11e86e1b70245eb737d3d037db445f7697239efa`; CI run #192 passed.
- New normative audit artifact: `spec/V0.2_CONFORMANCE_MATRIX.md`. It maps requirements to test names and marks known gaps rather than claiming full conformance.
- Issue #15 remains open. Next priorities: v0.2-specific lexical/UTF-8/CRLF/tab/source-span tests; diagnostic accumulation and the 64 + DM9001 cap; inherited v0.1 arithmetic edge cases in the v0.2 interpreter; successful 256-frame boundary; verifier total-node limit and remaining malformed-IR invariants.
- Do not start native code generation or close issue #15 until the matrix is satisfied. Preserve ADR 0003 and frozen v0.1.


## 10H. v0.2 lexical/runtime/resource test coverage (2026-12-26)

- PR #24 merged as `35d8a484fabed596d2892e3836e226ec538ac8db`; CI run #200 passed 113 library tests, 7 CLI tests, 3 integration tests, formatting, Clippy, and CLI smoke checks.
- Added v0.2-specific UTF-8 byte-span, CRLF/tab/comment, lexical 64+DM9001 cap, inherited arithmetic edge-case, exact 256-frame boundary, and independent typed-IR total-expression-node tests.
- Updated `spec/V0.2_CONFORMANCE_MATRIX.md`.
- Highest-priority remaining audit item: implement bounded parser/semantic diagnostic accumulation consistent with the frozen 64 + DM9001 contract; current v0.2 parser and semantic checker stop at their first error.
- Other remaining items: malformed parser/source-span cases and remaining malformed-IR invariants. Issue #15 remains open.


## 10I. v0.2 parser/semantic diagnostic accumulation merged (2026-12-27)

- PR #26: https://github.com/Ayhan8286/darkmatter/pull/26 — merged.
- CI run #214 passed formatting, Clippy, the complete Rust test suite, and CLI smoke checks on Rust 1.101.0.
- Parser recovery synchronizes at top-level function boundaries and accumulates independent syntax errors.
- Function declaration limits count malformed declarations as well as successfully parsed functions.
- Semantic analysis accumulates independent errors across functions, with at most one semantic error per function to prevent cascades.
- Parser and semantic phases both enforce the normative 64-diagnostic cap plus one DM9001 suppression notice.
- Exact primary spans are tested for malformed function names, parameter syntax/types, return signatures, missing semicolons, and missing return statements.
- PR #25's tests were incorporated into PR #26; PR #25 is closed as superseded.
- Issue #15 remains open. Continue with the full diagnostic code/phase/span matrix, adversarial malformed typed-IR verifier invariants, and all remaining gaps in `spec/V0.2_CONFORMANCE_MATRIX.md`.
- Preserve v0.1/v0.2 frozen semantics and ADR 0003. Do not begin native code generation until issue #15's exit criteria are met.


## 10J. Malformed typed-IR verifier invariants covered (2026-12-27)

- PR #27: https://github.com/Ayhan8286/darkmatter/pull/27 — merged.
- CI run #221 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.
- Independent verifier tests reject invalid entry indices/signatures, duplicate function identity, malformed call arity, corrupted parameter/local slots, and duplicate parameter/local names.
- Updated `spec/V0.2_CONFORMANCE_MATRIX.md` with the new evidence.
- Issue #15 remains open. Next priority: complete the exact diagnostic code/phase/primary-span matrix and inspect all remaining verifier branches for missing adversarial tests.
- Preserve frozen language specifications and ADR 0003; no native backend or deferred language features yet.


## 10K. v0.2 diagnostic code and primary-span coverage expanded (2026-12-27)

- PR #28: https://github.com/Ayhan8286/darkmatter/pull/28 — merged.
- CI run #231 passed 126 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.
- Added exact semantic spans for DM3001, DM3002, DM3003, DM3005–DM3009.
- Added runtime operator spans for DM4001–DM4003; DM4004 call-site span was already covered.
- Added DM5001 verifier-refusal span coverage.
- Added DM1005 structural resource-limit spans, including a balanced AST-node overflow test independent of depth limits.
- Added DM9001 suppression-span assertions for lexical, parser, and semantic phases.
- Remaining exact-span gaps: DM1002 integer literal range, DM1003 source byte limit, and DM1004 token limit. DM3004 remains reserved and is not emitted by v0.2.
- Issue #15 remains open; continue the last lexical span gaps and inspect remaining verifier/conformance gaps before closing the milestone.


## 10L. All emitted v0.2 diagnostic primary spans covered (2026-12-27)

- PR #29: https://github.com/Ayhan8286/darkmatter/pull/29 — merged; CI #238 passed 127 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #30: https://github.com/Ayhan8286/darkmatter/pull/30 — merged; CI #240 passed formatting, Clippy, the full test suite, and CLI smoke checks.
- DM1002, DM1003, and DM1004 now have exact lexical resource diagnostic spans.
- DM1005 expression-nesting overflow now has an exact primary-span assertion.
- The conformance matrix records code/phase/primary-span coverage for all emitted v0.2 diagnostics: DM1001–DM1005, DM2001–DM2002, DM3001–DM3003 and DM3005–DM3009, DM4001–DM4004, DM5001, and DM9001. DM3004 is reserved and not emitted.
- PR #31 expands comparison/equality precedence and runtime associativity tests (CI #249). Issue #15 remains open for the remaining malformed-IR/verifier conformance audit. Do not begin native code generation yet.


## 10M. Comparison precedence and associativity coverage expanded (2026-12-27)

- PR #31: https://github.com/Ayhan8286/darkmatter/pull/31 — merged.
- CI run #249 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.
- Parser tracks equality and ordered-comparison non-associativity independently by precedence level.
- Tests cover mixed-precedence rejection, valid operator orderings, parenthesized grouping, arithmetic left associativity, and runtime comparison precedence.
- Conformance matrix now marks total typed-IR node-limit verifier testing covered.
- Conditional conditions are evaluated once by the interpreter's explicit task stack. No direct behavioural test is possible because v0.2 expressions are pure and side-effect-free; this is documented in the matrix.
- PR #32 and PR #33 complete the current malformed typed-IR verifier mutation suite (CI #256 and #259). PR #34 verifies compilation-unit-wide AST-node budgets and parameter-inclusive local limits in parser and verifier (CI #266). Issue #15 remains open for final end-to-end conformance review and v0.1 compatibility verification.


## 10N. Current typed-IR verifier invariant suite covered (2026-12-27)

- PR #32: https://github.com/Ayhan8286/darkmatter/pull/32 — merged; CI #256 passed 132 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #33: https://github.com/Ayhan8286/darkmatter/pull/33 — merged; CI #259 passed 133 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- Added adversarial verifier mutations for empty programs, malformed local type-table shape, unary/binary/comparison operand tags, local initializer type/table mismatch, and direct non-entry function return type mismatch.
- Conformance matrix now marks all current typed-IR verifier invariants covered. Any future verifier branch must have a corresponding malformed-IR regression test.
- Issue #15 remains open for final end-to-end matrix review, v0.1 corpus preservation, and any remaining language/runtime edge cases.


## 10O. Compilation-unit resource budget coverage expanded (2026-12-27)

- PR #34: https://github.com/Ayhan8286/darkmatter/pull/34 — merged.
- CI run #266 passed 136 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- Added parser coverage proving the AST expression-node budget is shared across functions: two individually valid expressions exceed the limit only when combined.
- Added parser and independent verifier coverage proving parameters count toward the per-function local-binding limit.
- No language or resource limit changed.
- Issue #15 remains open for final end-to-end review of the v0.2 contract and v0.1 compatibility.


## 10P. Function scope and conditional branch syntax covered (2026-12-27)

- PR #35: https://github.com/Ayhan8286/darkmatter/pull/35 — merged.
- CI run #274 passed 138 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- Tests prove all functions are checked even when unreachable, locals with the same name are independent across functions, parameters are visible in local initializers, and a local is not visible in its own initializer.
- Conditional branches reject declarations, return, and multiple expressions.
- Issue #15 remains open for final compatibility/non-goal review.


## 10Q. Excluded v0.2 features explicitly rejected (2026-12-27)

- PR #36: https://github.com/Ayhan8286/darkmatter/pull/36 — merged.
- CI run #281 passed 139 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- Added negative tests for &&/||, nested function declarations, assignment/mutation, function values, and indirect calls.
- Duplicate function names/overloading remain rejected by the unique function-name semantic rule.
- Issue #15 is now closed after the full v0.2 conformance and v0.1 compatibility review; final CI run #292 is green.


## 10R. Verifier cross-function expression-node budget covered (2026-12-27)

- PR #37: https://github.com/Ayhan8286/darkmatter/pull/37 — merged.
- CI run #287 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- A single balanced 16,383-node function expression verifies successfully; two such individually valid expressions across functions are rejected by the shared verifier budget.
- The conformance matrix now explicitly records cross-function expression-node coverage in both parser and verifier.
- Issue #15 remains open for final v0.1 compatibility and closure review.


## 10S. DM-LANG v0.2 interpreter-backed vertical slice complete (2026-12-27)

- Issue #15: https://github.com/Ayhan8286/darkmatter/issues/15 — closed as completed.
- Full normative v0.2 conformance matrix reviewed; no Gap or Partially covered rows remain.
- Final CI run #292 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.
- The v0.1 conformance corpus remains unchanged. The v0.1 compiler in src/lib.rs only gained the separate v0.2 module export; default CLI language version remains v0.1.
- No native backend or deferred features were introduced.
- Next phase requires a separate design issue against the bootstrap roadmap and ADR 0003. Do not begin native code generation or v0.3 expansion without approved scope.


## 11. 2026-12-27 — next language design milestone

Issue #38 is the active design task: https://github.com/Ayhan8286/darkmatter/issues/38

The v0.2 interpreter-backed compiler vertical slice is complete. The next design investigation must compare records, enums, arrays/vectors/slices, iteration, structured errors, and their memory/resource dependencies. The high-level direction was approved on 2026-12-28; detailed semantics and implementation remain unapproved.

Keep v0.1 and v0.2 frozen. Preserve ADR 0003 and the permanent reference interpreter. Native code generation, LLVM/MLIR integration, and self-hosting are not automatic next steps.


## 12. 2026-12-28 — v0.3 direction approved; review drafts prepared

- Owner approved the high-level bounded structured-data direction on 2026-12-28.
- PR #40: https://github.com/Ayhan8286/darkmatter/pull/40 contains `spec/V0.3_LANGUAGE_SPEC_DRAFT.md` and `spec/V0.3_GRAMMAR_DRAFT.ebnf.md`.
- Proposed scope: records, tagged variants, exhaustive match, fixed-size arrays, explicit var locals/restricted assignment, while loops with deterministic fuel, and user-defined result/error variants.
- Detailed semantics and exact resource limits remain provisional. No v0.3 implementation has started or been approved.
- v0.1/v0.2 remain frozen; ADR 0003 remains accepted. Do not jump to native code generation, LLVM/MLIR, or self-hosting.
- PR #39 CI run #303 passed. PR #40 CI run #305 was queued/in progress at the last check.

**Next:** review and resolve the v0.3 semantic freeze gates before freezing the normative spec or creating an implementation issue.


## 13. v0.3 resource-model and conformance research

- PR #40 adds resource-model research and a planned conformance matrix.
- Issue #41: https://github.com/Ayhan8286/darkmatter/issues/41 tracks aggregate layout, storage budgets, and deterministic fuel.
- Confirmed v0.2 limits remain frozen: 1 MiB source, 65,536 tokens, 128 nesting, 256 functions, 64 parameters/function, 4,096 locals/function, 16,384 expression nodes, 64 diagnostics + DM9001, 256 active frames.
- v0.2 interpreter uses explicit expression task/value stack; function calls remain bounded recursive frames. v0.2 values are only i64/bool.
- v0.3 must define bounded aggregate layout/storage/copy, checked arithmetic, preflight allocation, deterministic fuel, and independent verifier recomputation before implementation.
- No numeric limits have been guessed and no v0.3 implementation is authorized.
