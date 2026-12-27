# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-27  
**Current stage:** DM-LANG-0.1 and 0.2 frozen; v0.2 compiler/interpreter vertical slice complete  
**Active task:** Design the next DM-LANG capability milestone under issue #38  
**Tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/38  
**Completed tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/6 (closed)

This is the durable handoff between ChatGPT chats, other AI models, agents, and human work sessions. Always inspect the live repository before continuing.

## 1. Read first

1. `AI_CONTEXT.md`
2. `AGENTS.md`
3. `docs/PROJECT_STATE.md`
4. This handoff
5. `decisions/0003-rust-compiler-core-and-semantic-ir.md`
6. `spec/V0.1_LANGUAGE_SPEC.md`
7. `spec/V0.1_GRAMMAR.ebnf.md`
8. `docs/COMPILER_BLUEPRINT.md`

Then inspect the current branch, latest commits, source tree, issues, tests, and latest CI run.

## 2. Project in one paragraph

Darkmatter is an AI-native universal software ecosystem intended to combine a precisely specified language, compiler, runtime/SDK, project Blueprint, AI-agent collaboration layer, developer tooling, package/build system, and staged multi-platform support. Its priorities are AI-native development, broad platform reach, performance, security, reliability, and human control. The first Rust compiler vertical slice for DM-LANG-0.1 is implemented and verified.

## 3. Accepted compiler architecture

ADR 0003 accepts:
- Rust for compiler and core developer tooling.
- Darkmatter-owned typed semantic IR.
- Permanent reference interpreter over verified IR.
- Backend-neutral code-generation boundary.
- LLVM as leading native backend candidate, not yet integrated or version-pinned.
- MLIR deferred until concrete needs justify its complexity.

Do not casually change these decisions. Any reversal requires new evidence and a superseding ADR.

## 4. Normative v0.1 language specification

Read `spec/V0.1_LANGUAGE_SPEC.md` (DM-LANG-0.1) and `spec/V0.1_GRAMMAR.ebnf.md`.

The subset contains exactly one `fn main() -> i64`, one source file, ASCII identifiers, decimal integer literals, `//` comments, immutable `let` bindings, i64 expressions, parentheses, unary minus, `+`, `-`, `*`, `/`, `%`, specified precedence, sequential name visibility, no shadowing, checked arithmetic, and defined division/remainder behavior.

Do not add parameters, multiple functions, booleans, strings, mutation, loops, conditionals, generics, async, concurrency, heap model, or FFI in the first slice.

## 5. Current implementation

Repository files:
- `Cargo.toml`, `Cargo.lock`
- `rust-toolchain.toml` (Rust 1.101.0)
- `src/lib.rs` (lexer, parser, semantic resolution, typed IR, verifier, interpreter, 68 compiler unit tests)
- `src/main.rs` (CLI plus 3 source-location unit tests)
- `examples/hello.dm`
- `tests/conformance.rs` and 10 fixture files
- `spec/V0.1_CONFORMANCE_MATRIX.md`
- `.github/workflows/ci.yml`

The initial implementation uses no third-party Rust dependencies and is a single crate. Keep it that way until module/crate boundaries offer a concrete benefit.

## 6. Latest verified CI

GitHub Actions run #116:
https://github.com/Ayhan8286/darkmatter/actions/runs/51927481711

On pinned Rust 1.101.0:
- Formatting check passed.
- Clippy with warnings denied passed.
- 68 compiler unit tests passed.
- 3 CLI source-location unit tests passed.
- 3 spec-conformance integration tests passed.
- CLI smoke checks passed, including running `examples/hello.dm` and checking expected output `42`.

This run validates the source code at PR #13's head. Later commits recorded the spec freeze and updated documentation only.

Always inspect the latest CI run before making claims about the current tip.

## 7. Completed milestone — issue #4

PR #5 was merged: https://github.com/Ayhan8286/darkmatter/pull/5

- Added `compile_diagnostics` while preserving the original `compile` API.
- Added multi-error lexer and semantic diagnostics, bounded parser recovery, CLI multi-error output, and resource limits.
- Added a regression test preventing false unresolved-name cascades after an invalid initializer.
- CI run #87 passed formatting, Clippy, 40 unit tests, 3 conformance integration tests, and CLI smoke checks.
- Issue #4 is closed.

## 8. Completed conformance audit — issue #6 closed

Audit PRs #7–#13 are merged:
- #7–#8: numeric bounds, arithmetic, precedence/associativity, comments, whitespace, UTF-8 spans, and unsupported syntax.
- #9: CLI line/column positions for Unicode, CRLF, and tabs.
- #10: exact compile-time and runtime primary spans.
- #11: deterministic rejection of unsupported constructs and DM3004 clarification.
- #12: remaining lexical/signature cases and normative-to-test conformance matrix.
- #13: straight-line IR contract clarification and nested local-slot verification.

The normative spec, grammar, and conformance matrix are frozen for v0.1. CI run #116 passed formatting, Clippy, 68 compiler unit tests, 3 CLI unit tests, 3 integration tests, and CLI smoke checks.

Do not change v0.1 syntax or observable semantics without a documented spec revision. Next: issue #14 — map the compiler's capability gaps, propose the smallest coherent v0.2 scope, define v0.1 compatibility, and design staged self-hosting with verifiable bootstrap stages. Produce design docs/ADRs before implementation.

## 9. Open decisions intentionally deferred

- LLVM binding/version and native backend.
- WebAssembly backend and runtime.
- Memory/ownership/GC model.
- General error/effect model.
- Concurrency and async semantics.
- Multiple modules, packages, and dependency model.
- License.

Do not expand the diagnostics task to solve these.

## 10. Session completion checklist

At the end of meaningful work:
- State exactly what changed.
- Record commits, PRs, issues, branch, and files.
- Record commands and actual test/build outputs.
- Update `docs/PROJECT_STATE.md`.
- Update this handoff and roadmap.
- Update `AI_CONTEXT.md` when accepted decisions or project direction change.
- List unresolved questions and blockers.
- State the exact next action.
- Never claim an unrun test passed.

## 11. Handoff template

### YYYY-MM-DD — Session summary
- **Agent/model:** [name if known]
- **Branch:** [branch]
- **Commits/PRs:** [links]
- **Completed:** [verified work]
- **Tests/checks:** [commands and actual outcomes]
- **Decisions:** [ADR links, or none]
- **Open questions:** [unresolved items]
- **Blockers:** [blockers, or none]
- **Current status:** [what is actually working]
- **Next exact action:** [one concrete next step]
## 12. 2026-12-26 — Issue #14 design proposal drafted

Created three non-normative documents:
- docs/LANGUAGE_CAPABILITY_GAP_ANALYSIS.md
- spec/V0.2_PROPOSAL.md
- docs/BOOTSTRAP_DESIGN.md

The capability analysis maps compiler components to language core, standard library, host/runtime APIs, and build/module-system needs. It concludes that v0.2 should first establish multi-function programs and typed branching; compiler data structures, strings, loops, modules, memory management, and host APIs should be staged later.

The v0.2 proposal recommends:
- Multiple functions, typed parameters, and calls.
- i64 and bool, comparisons, and a typed if/else expression.
- Immutable locals and explicit lexical-scope rules.
- Bounded call-stack semantics and structured stack-exhaustion errors.
- Explicit language-version selection to preserve frozen v0.1 behaviour.
- Interpreter-first implementation; no native backend in this vertical slice.

The bootstrap design defines Rust Stage 0, DM-LANG Stage 1, and Stage 2 self-rebuild. It requires conformance tests, independent IR verification, differential checks against the Rust reference interpreter, reproducible artifacts, provenance, and explicit host capabilities. DDC is a later hardening option, not a prerequisite.

**No source code, v0.1 specification, grammar, or architecture decision was changed.** ADR 0003 remains accepted. No v0.2 feature is normative or implemented. No CI run was triggered by these documentation-only commits; latest recorded implementation evidence remains CI run #116.

### Exact next action

Owner review of spec/V0.2_PROPOSAL.md. After approval/revision, write a normative v0.2 language specification and grammar, then create one tightly scoped implementation issue. Do not begin implementation before that review.
## 13. 2026-12-26 — v0.2 specification and grammar drafts

Created:
- spec/V0.2_LANGUAGE_SPEC_DRAFT.md
- spec/V0.2_GRAMMAR_DRAFT.ebnf.md

These drafts expand the initial proposal into a concrete semantic and syntax contract for review. They define multiple functions, typed parameters/calls, i64/bool, comparisons, if/else expression branches, left-to-right evaluation, direct recursion, call-depth limit, typed IR/verifier requirements, and explicit language-version selection. The proposed call-depth limit is 256 active frames with structured runtime error DM4004.

Both files remain explicitly proposed, non-normative, and unfrozen. No source code was changed. v0.1 remains frozen and is still the default version during transition. Diagnostic-code allocation and implementation resource limits need final review. Do not implement until the owner accepts the scope and drafts are finalized.


## 2026-12-26 owner approval — v0.2 frozen; implementation next

The owner explicitly approved the complete DM-LANG-0.2 design, including feature boundaries, conditional-expression syntax, comparison rules, exclusion of logical short-circuit operators, 256-frame call-depth limit, v0.1 default/version selection, diagnostic codes, and resource limits.

Normative frozen documents:
- `spec/V0.2_LANGUAGE_SPEC.md`
- `spec/V0.2_GRAMMAR.ebnf.md`

The `*_DRAFT*` files are superseded pointers only.

Implementation tracking issue: https://github.com/Ayhan8286/darkmatter/issues/15

Next: inspect the live repository and issue #15, then implement the approved interpreter-backed v0.2 vertical slice in small reviewable PRs. Preserve v0.1 behaviour and conformance fixtures. Extend and independently verify typed IR before the interpreter executes new IR. Add tests for every approved semantic edge case and resource limit.

Do not add native code generation, loops, strings, collections, modules, mutation, FFI, concurrency, or AI-agent runtime to this milestone. Do not alter ADR 0003 without evidence and a superseding ADR. CI must be green before merge; do not claim local Rust testing if the toolchain is unavailable.


## 2026-12-26 — v0.2 implementation core merged

The owner-approved v0.2 specification remains frozen in:
- `spec/V0.2_LANGUAGE_SPEC.md`
- `spec/V0.2_GRAMMAR.ebnf.md`

Implementation PRs #16–#19 are merged:
- v0.2 lexer/parser and AST.
- Multi-function name resolution and i64/bool type checking.
- Darkmatter-owned typed IR and independent verifier.
- Reference interpreter with checked arithmetic, lazy if expressions, calls, recursion, and 256 active-frame limit.
- CLI `--language-version 0.1|0.2`, with v0.1 preserved as the default.
- v0.2 example and CI smoke tests.

Latest PR CI passed formatting, Clippy with warnings denied, 99 library tests, 7 CLI unit tests, 3 integration tests, and CLI smoke tests.

**Issue #15 remains open.** Next action is a final conformance/resource-safety audit against every normative section of the v0.2 spec. Prioritize verifier limits and protection against adversarial/deep IR, diagnostic accumulation/caps, precise spans for new diagnostics, and missing semantic/runtime edge-case tests. Do not start native code generation or deferred language features. Keep the v0.1 corpus unchanged. No local Rust toolchain is available; use GitHub Actions for authoritative Rust verification.


## 14. 2026-12-26 — latest session handoff: v0.2 resource safety

This section supersedes earlier next-action notes in this handoff.

### Current repository state
- DM-LANG-0.1 remains frozen and unchanged.
- DM-LANG-0.2 normative spec and grammar remain frozen at `spec/V0.2_LANGUAGE_SPEC.md` and `spec/V0.2_GRAMMAR.ebnf.md`.
- PRs #16–#19 are merged and provide the complete v0.2 parser, semantic analysis, typed IR/verifier, reference interpreter, and CLI version selection.
- PR #20 is merged: https://github.com/Ayhan8286/darkmatter/pull/20
  - Enforces complete AST expression depth, including long left-associative chains and mixed-precedence shapes.
  - Adds independent verifier limits for function count, parameter count, local count, expression depth, and total IR expression nodes.
  - Main CI run #175 passed: https://github.com/Ayhan8286/darkmatter/actions/runs/51943326642
- PR #21 is merged: https://github.com/Ayhan8286/darkmatter/pull/21
  - Replaces recursive expression evaluation with an explicit heap-backed task/value stack.
  - Preserves left-to-right operand/argument evaluation, lazy conditional branches, runtime diagnostics, and bounded function recursion.
  - Adversarial nested-call test verifies DM4004 is reached without host expression-stack exhaustion.
  - PR CI run #177 passed 103 library tests, 7 CLI tests, 3 conformance integration tests, formatting, Clippy, and CLI smoke checks: https://github.com/Ayhan8286/darkmatter/actions/runs/51943480270

### Active issue
Issue #15 remains open: https://github.com/Ayhan8286/darkmatter/issues/15

### Exact next actions
1. Complete a line-by-line v0.2 spec-to-test matrix.
2. Add tests for every diagnostic code, phase, source span, accumulation/cap behavior, argument type mismatch, bool inequality, runtime comparison operators, malformed typed-IR calls/signatures/branches, and verifier parameter/local/node limits.
3. Re-run full CI on the latest main commit and preserve the v0.1 suite unchanged.
4. Close issue #15 only after all normative acceptance criteria are demonstrably covered.

### Operating constraints
- Current local environment has no Rust toolchain; GitHub Actions is authoritative. Never claim local cargo tests ran.
- Preserve ADR 0003: Rust host, Darkmatter-owned typed IR, independent verifier, permanent reference interpreter. No LLVM binding/version selected.
- No native backend or deferred features in issue #15.
- At end of the next substantial session, update this handoff, project state, roadmap, and issue comments with exact evidence.


## 15. 2026-12-26 — semantic/verifier coverage and conformance matrix

This section supersedes earlier next-action notes.

### Merged work
- PR #22: https://github.com/Ayhan8286/darkmatter/pull/22 — merged as `772b90cd92a0b5762b1b1602c8e3ade5751f0ef3`.
  - Added first/later function argument type mismatch tests with exact source-span assertions.
  - Added runtime coverage for all ordered comparisons and bool equality/inequality.
  - Added independent verifier rejection tests for parameter/local limits, malformed call targets/argument types, return signature mismatch, and malformed conditional types.
  - CI run #190 passed formatting, Clippy, 108 library tests, 7 CLI tests, 3 integration tests, and CLI smoke checks.
- PR #23: https://github.com/Ayhan8286/darkmatter/pull/23 — merged as `11e86e1b70245eb737d3d037db445f7697239efa`.
  - Added `spec/V0.2_CONFORMANCE_MATRIX.md`, mapping normative requirements to concrete tests and explicitly listing remaining gaps.
  - CI run #192 passed formatting, Clippy, tests, and CLI smoke checks.

### Active issue
Issue #15 remains open: https://github.com/Ayhan8286/darkmatter/issues/15

### Exact next action
Work from `spec/V0.2_CONFORMANCE_MATRIX.md`. Prioritize:
1. v0.2-specific UTF-8, CRLF, tab, comment, malformed lexical input, and exact diagnostic span tests.
2. Diagnostic accumulation and exactly 64 diagnostics plus one DM9001 suppression notice across the v0.2 compile pipeline; inspect whether parser and semantic stages currently stop after one error.
3. Inherited arithmetic edge cases in the v0.2 interpreter: min-i64 / -1 and % -1, subtraction/multiplication overflow, and signed quotient/remainder.
4. Exact successful 256-frame boundary, in addition to the existing DM4004 overflow test.
5. Independent verifier total-expression-node cap and remaining malformed-IR invariants.
6. Full diagnostic code/phase/primary-span table.

Do not weaken the frozen spec to fit implementation behaviour. If a requirement is genuinely unobservable (e.g. evaluating a pure condition more than once with no side effects), document the semantic reasoning rather than adding a misleading test.

### Operating constraints
- No local Rust toolchain; GitHub Actions is authoritative.
- Preserve frozen v0.1 and ADR 0003.
- Keep issue #15 open until every matrix gap is tested or explicitly resolved by owner-approved spec clarification.
- No native backend or deferred language features in this milestone.


## 16. 2026-12-26 — v0.2 lexical/runtime/resource test gaps closed

- PR #24 merged: https://github.com/Ayhan8286/darkmatter/pull/24 (merge commit `35d8a484fabed596d2892e3836e226ec538ac8db`).
- CI run #200 passed formatting, Clippy with warnings denied, 113 library tests, 7 CLI tests, 3 integration tests, and CLI smoke checks: https://github.com/Ayhan8286/darkmatter/actions/runs/51946777706.
- Added v0.2-specific UTF-8 byte-span, CRLF, tab, Unicode-comment, and lexical diagnostic cap tests (64 + DM9001).
- Added min-i64 / -1 and % -1, subtraction/multiplication overflow, signed quotient/remainder, exact 256-frame success/failure boundary, and independent verifier total-expression-node limit tests.
- Updated `spec/V0.2_CONFORMANCE_MATRIX.md`.

### Next exact action
The largest remaining gap is diagnostic accumulation: v0.2 lexer caps lexical errors, but `parse()` currently wraps a single parser error and `type_check()` returns the first semantic error. Inspect the v0.1 diagnostic recovery architecture and implement bounded v0.2 parser/semantic recovery that honours the frozen 64 + DM9001 contract without cascade diagnostics. Add exact count, suppression, phase, code, and span tests. Keep this work focused; preserve the existing typed IR/verifier boundary and v0.1 behaviour.

Other remaining gaps: malformed parser-input/source-span cases, malformed typed-IR call arity/duplicate function/entry/slot invariants, and final full matrix review. Issue #15 remains open.


## 17. 2026-12-27 — parser and semantic diagnostic accumulation merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/26  
**CI:** run #214 passed formatting, Clippy, tests, and CLI smoke checks on Rust 1.101.0.

What changed:
- v0.2 parser recovers at top-level function boundaries and accumulates independent syntax errors.
- The parser's function-count resource limit counts malformed declarations too.
- v0.2 semantic analysis accumulates independent errors across functions; it reports at most one semantic error per function to avoid cascades.
- Both phases enforce 64 diagnostics plus one `DM9001` suppression notice.
- Added malformed signature/parameter/return syntax tests with exact primary spans.
- PR #25 was closed as superseded after its tests were incorporated into PR #26.

The v0.2 specification and grammar remain frozen. Issue #15 remains open.

**Next work:**
1. Complete the exact diagnostic code/phase/primary-span matrix for all normative v0.2 diagnostics.
2. Finish adversarial malformed typed-IR verifier cases (function identity, entry signature/index, call arity, slots, and branch/type invariants).
3. Reconcile every remaining **Gap** in `spec/V0.2_CONFORMANCE_MATRIX.md` with tests or an explicit owner-approved specification clarification.
4. Update the matrix and handoff after each verified change. Close issue #15 only when all normative exit criteria are satisfied.


## 18. 2026-12-27 — malformed typed-IR verifier tests merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/27  
**CI:** run #221 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.

New adversarial typed-IR mutations are independently rejected for:
- Invalid entry index and invalid main signature.
- Duplicate function names/identity.
- Wrong call argument count.
- Corrupted parameter and local slots.
- Duplicate parameter/local names.

The conformance matrix has been updated. These additions are tests only; no language or runtime semantics changed.

**Next:** finish the exact normative diagnostic code/phase/primary-span matrix, then inspect every remaining verifier branch for missing independent adversarial coverage. Issue #15 remains open.


## 19. 2026-12-27 — diagnostic code and primary-span tests merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/28  
**CI:** run #231 passed 126 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

Coverage added:
- Exact semantic primary spans for DM3001, DM3002, DM3003, DM3005–DM3009.
- Runtime operator spans for DM4001–DM4003; DM4004 call-site span remains covered.
- DM5001 refusal-of-unverified-IR span.
- DM1005 function/parameter/local/expression-node resource-limit spans.
- DM9001 suppression spans for lexical, parser, and semantic diagnostics.
- Expression-node-limit test now uses a balanced expression tree to test the node budget independently of the nesting limit.

Remaining exact-span gaps: DM1002, DM1003, DM1004. DM3004 is reserved and is not emitted by v0.2. Issue #15 remains open.


## 20. 2026-12-27 — emitted v0.2 diagnostic spans completed

**Merged PRs:** [#29](https://github.com/Ayhan8286/darkmatter/pull/29), [#30](https://github.com/Ayhan8286/darkmatter/pull/30)

- PR #29 adds exact spans for DM1002, DM1003, and DM1004; CI #238 passed 127 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #30 adds exact DM1005 expression-nesting overflow span coverage; CI #240 passed.
- The conformance matrix now marks exact code/phase/primary-span coverage complete for all emitted v0.2 diagnostics. DM3004 remains reserved and is not emitted by v0.2.

**Next:** continue the remaining semantic/runtime and malformed-IR/verifier conformance audit. Issue #15 remains open.


## 21. 2026-12-27 — comparison precedence and associativity coverage merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/31  
**CI:** run #249 passed formatting, Clippy, the full Rust test suite, and CLI smoke checks on Rust 1.101.0.

- Parser now records non-associative operator use independently by precedence level.
- Added mixed-precedence chain rejection, valid comparison/equality orderings, parenthesized grouping, and runtime associativity assertions.
- Conformance matrix now marks arithmetic left associativity, reverse mixed comparison precedence, and independent typed-IR node-limit testing covered.
- Conditional condition evaluation is implemented once in the explicit-stack interpreter. A direct behavioural test is not possible because v0.2 expressions have no side effects; repeated evaluation is observationally equivalent for valid pure expressions.

**Next:** inspect remaining independent verifier branches for missing malformed-IR mutations, especially local type table shape and unary/binary operator operand tags. Issue #15 remains open.


## 22. 2026-12-27 — current typed-IR verifier invariant suite completed

**Merged PRs:** [#32](https://github.com/Ayhan8286/darkmatter/pull/32), [#33](https://github.com/Ayhan8286/darkmatter/pull/33)

- PR #32 adds malformed-IR tests for empty programs, local type-table length, unary/binary/comparison operand types, and local initializer type/table tampering. CI #256 passed 132 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- PR #33 adds direct function return-type mismatch coverage. CI #259 passed 133 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.
- The conformance matrix now marks every current typed-IR verifier invariant covered, including resource limits, expression depth/node budgets, call targets/arity/argument types, operator types, conditionals, slots, tables, names, and return types.

**Next:** final end-to-end review of every row in `spec/V0.2_CONFORMANCE_MATRIX.md`, including preserving the v0.1 corpus and verifying no documented gaps remain. Issue #15 stays open until that review passes.


## 23. 2026-12-27 — compilation-unit resource budget tests merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/34  
**CI:** run #266 passed 136 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks on Rust 1.101.0.

- Parser now has a regression test proving expression nodes are counted across multiple functions in one compilation unit.
- Parser test proves parameters count toward the per-function local-binding limit.
- Independent typed-IR verifier test proves the same parameter-inclusive local limit.
- All three tests pass; no language/resource limit was changed.

**Next:** final end-to-end review of every v0.2 normative rule and the frozen v0.1 compatibility contract. Issue #15 remains open.


## 24. 2026-12-27 — function scope and conditional branch syntax tests merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/35  
**CI:** run #274 passed 138 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.

- Proved unreachable functions are still type-checked.
- Proved local names are scoped independently per function.
- Proved parameters are visible in local initializers and a local is not visible in its own initializer.
- Added negative syntax coverage for conditional branches containing local declarations, return, or multiple expressions.
- Updated the conformance matrix.

**Next:** final compatibility/non-goal audit, including explicit rejection coverage for features intentionally excluded from v0.2. Issue #15 remains open.


## 25. 2026-12-27 — excluded v0.2 features explicitly rejected

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/36  
**CI:** run #281 passed 139 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.

Added negative coverage for logical AND/OR, nested function declarations, assignment/mutation, function values, and indirect calls. Duplicate function names/overloading remain rejected by DM3005.

The conformance matrix now includes the explicitly excluded feature set. Issue #15 remains open for final end-to-end contract and v0.1 compatibility review.


## 26. 2026-12-27 — verifier cross-function node budget test merged

**Merged PR:** https://github.com/Ayhan8286/darkmatter/pull/37  
**CI:** run #287 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy, and CLI smoke checks.

- One 16,383-node balanced expression in a function verifies successfully.
- Two individually valid function expressions exceed the shared compilation-unit budget and are rejected by the independent verifier.
- Updated the conformance matrix to distinguish parser and verifier cross-function budget evidence.

**Next:** final v0.1 compatibility and issue #15 closure review.


## 27. 2026-12-27 — DM-LANG v0.2 vertical slice complete

Issue #15 is closed: https://github.com/Ayhan8286/darkmatter/issues/15

- Full normative v0.2 matrix reviewed; no Gap or Partially covered rows remain.
- Every emitted diagnostic code/phase/primary span and every resource limit has test coverage or an explicit pure-semantics rationale where direct observation is impossible.
- Parser and independent verifier both enforce and test compilation-unit-wide expression-node budgets across functions.
- v0.1 conformance corpus remains unchanged; the v0.1 compiler implementation is unchanged apart from the separate v0.2 module export. CLI default remains v0.1.
- Final main-branch CI run #292 passed 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.
- The frozen v0.2 scope is implemented as an interpreter-backed compiler vertical slice. No native backend or deferred language features were introduced.

**Next:** create a separate design issue for the next staged milestone, using the bootstrap roadmap and ADR 0003. Do not start native code generation or v0.3 language expansion without an approved scope/ADR.


## 28. 2026-12-27 — next language design milestone opened

**Design issue:** https://github.com/Ayhan8286/darkmatter/issues/38

The v0.2 interpreter-backed compiler vertical slice is complete. Issue #15 is closed. The next milestone is deliberately design-only: evaluate records, enums, arrays/vectors/slices, iteration, structured error values, and the memory/resource semantics required to support them safely.

The high-level v0.3 direction was approved by the project owner on 2026-12-28. Detailed syntax and semantics remain provisional; no normative specification or implementation has been approved. Keep v0.1 and v0.2 frozen. Preserve ADR 0003: Rust compiler host, Darkmatter-owned typed IR, independent verifier, and permanent reference interpreter. Do not jump to native code generation, LLVM, MLIR, or self-hosting.

Latest recorded main CI run #296 passed after the documentation updates. The completed implementation evidence includes 140 library tests, 7 CLI tests, 3 conformance tests, formatting, Clippy with warnings denied, and CLI smoke checks on Rust 1.101.0.

**Exact next action:** complete the design investigation in issue #38, then resolve the remaining semantic decisions in a normative specification draft for owner review. Do not implement until that specification and a separate implementation scope are approved.


## 29. 2026-12-28 — v0.3 direction approved; review drafts prepared

**Design tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/38  
**Review PR:** https://github.com/Ayhan8286/darkmatter/pull/40  
**Handoff PR:** https://github.com/Ayhan8286/darkmatter/pull/39

The owner approved the high-level bounded structured-data direction. PR #40 now contains a non-normative semantic draft and grammar draft. Proposed scope: records, tagged variants, exhaustive match, fixed-size arrays, explicit var locals with restricted assignment, while loops with deterministic fuel, and ordinary user-defined result/error variants.

The detailed contract is not yet approved. Freeze gates include deterministic aggregate layout and copy semantics; exact array/layout/storage/type-depth limits; fuel cost table and default; diagnostic catalogue and source spans; and assignment evaluation/failure order. Dynamic allocation, recursive aggregate types, references, strings/bytes, modules, exceptions, implicit error propagation, native code generation, and self-hosting remain deferred.

Keep v0.1 and v0.2 frozen and preserve ADR 0003. No implementation may begin until the owner approves the exact normative spec and a separate implementation issue is opened.

**Verification:** PR #39 documentation CI run #303 passed. PR #40 CI run #305 was queued/in progress at the last check; verify the live run before claiming success.

**Exact next action:** review and resolve the v0.3 draft's explicit freeze gates, then prepare the frozen normative spec, grammar, diagnostic catalogue, resource table, and conformance matrix for approval.


## 30. v0.3 resource-model and conformance research

Source review confirms v0.2's normative limits and current implementation shape. The v0.2 reference interpreter uses an explicit expression task/value stack, while function calls remain bounded to 256 active frames. Its values are primitive i64/bool, so aggregate layout/storage/copy budgets are new v0.3 responsibilities.

PR #40 now contains:
- docs/V0.3_RESOURCE_MODEL_RESEARCH.md
- spec/V0.3_CONFORMANCE_MATRIX_DRAFT.md

Issue #41 tracks evidence-backed aggregate layout, storage, and deterministic fuel design. Do not guess numeric limits: select a representation, derive worst-case live storage, implement checked layout/cost calculations in a prototype, then add exact-boundary and one-over-limit tests. Keep v0.1/v0.2 frozen and preserve ADR 0003. No v0.3 implementation is authorized yet.

Recommended architecture: Darkmatter-defined logical layout independent of Rust; reject recursive by-value aggregates; checked layout arithmetic; preflight allocation/copy; deterministic shared fuel; explicit interpreter control flow; independent verifier recomputes layout and resource invariants.
