# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-26  
**Current stage:** Diagnostics hardening implementation in progress on PR #5  
**Active task:** Harden diagnostics and parser error recovery  
**Tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/4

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
- `src/lib.rs` (lexer, parser, semantic resolution, typed IR, verifier, interpreter, 40 unit tests)
- `src/main.rs` (CLI)
- `examples/hello.dm`
- `tests/conformance.rs` and 10 fixture files
- `.github/workflows/ci.yml`

The initial implementation uses no third-party Rust dependencies and is a single crate. Keep it that way until module/crate boundaries offer a concrete benefit.

## 6. Latest verified CI

GitHub Actions run #45:
https://github.com/Ayhan8286/darkmatter/actions/runs/51923622866

On pinned Rust 1.101.0:
- Formatting check passed.
- Clippy with warnings denied passed.
- 27 unit tests passed.
- 3 spec-conformance integration tests passed.
- CLI smoke checks passed, including running `examples/hello.dm` and checking expected output `42`.

Always inspect the latest CI run before making claims about the current tip.

## 7. Immediate next task — issue #4

Improve compiler diagnostics and parser error recovery without changing DM-LANG-0.1 semantics.

1. Review diagnostic code consistency and source-span correctness.
2. Design safe synchronization points for parser recovery.
3. Consider changing compile API to return multiple diagnostics; document API impact.
4. Avoid cascades of misleading follow-on errors.
5. Ensure malformed/deeply nested input cannot panic, loop forever, or exhaust stack.
6. Add tests for multiple independent errors, unexpected EOF, malformed tokens, Unicode spans, and resource limits.
7. Run format, Clippy, tests, and CLI smoke checks in CI.

## 8. Current diagnostics hardening branch

- Branch: `compiler/diagnostic-recovery`
- PR: https://github.com/Ayhan8286/darkmatter/pull/5
- New API: `compile_diagnostics` returns a vector of diagnostics; existing `compile` remains source-compatible and returns the first diagnostic.
- Lexer aggregation, statement-level `let` recovery, semantic aggregation, CLI multi-error output, and resource limits have been implemented in the branch.
- Resource limits currently encoded in implementation: 1 MiB source, 65,536 tokens, 128 nested parentheses, 512 expression nodes, and 64 diagnostics plus one suppression notice.
- Added tests for multiple lexical, syntax, and semantic errors, unexpected EOF without cascading diagnostics, duplicate-plus-unresolved diagnostics in one binding, UTF-8 spans, a diagnostic cap, and resource limits. The branch contains 40 unit tests and the existing 3 integration tests; execution is pending.
- **CI is pending/unobserved.** No Rust compiler is installed in the working environment, and the GitHub connector currently returns no workflow runs or commit statuses for the PR head. Do not claim the branch compiles or tests pass until a GitHub Actions run confirms it.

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
