# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-26  
**Current stage:** First Rust compiler implementation for DM-LANG-0.1  
**Active task:** Finish pinned-toolchain and CLI smoke validation, then review compiler conformance  
**Tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/3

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

Then inspect the current branch, latest commits, source tree, issues, tests, and CI.

## 2. Project in one paragraph

Darkmatter is an AI-native universal software ecosystem intended to combine a precisely specified language, compiler, runtime/SDK, project Blueprint, AI-agent collaboration layer, developer tooling, package/build system, and staged multi-platform support. Its priorities are AI-native development, broad platform reach, performance, security, reliability, and human control. The first compiler slice is now implemented in Rust and is being validated against DM-LANG-0.1.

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
- `Cargo.toml`
- `rust-toolchain.toml` (Rust 1.101.0)
- `src/lib.rs` (lexer, parser, semantic resolution, typed IR, verifier, interpreter, tests)
- `src/main.rs` (CLI)
- `examples/hello.dm`
- `.github/workflows/ci.yml`

The initial implementation uses no third-party crates and is a single Cargo crate. Keep it that way until module/crate boundaries offer a concrete maintainability or testing benefit.

## 6. Test evidence and pending confirmation

GitHub Actions run #11 passed:
- formatting check,
- Clippy with warnings denied,
- 20 unit tests.

Run #11: https://github.com/Ayhan8286/darkmatter/actions/runs/51922884315

After run #11, Rust was pinned to 1.101.0 and CLI smoke commands were added to CI. Verify the latest run before stating that the latest commit is fully green.

The assistant's local container does not have Rust installed; use GitHub Actions as the current validation runner and report exact results.

## 7. Immediate next actions

1. Inspect the latest workflow run and confirm pinned toolchain installation, format check, Clippy, tests, and CLI smoke tests.
2. If any step fails, inspect logs, fix the source, and rerun CI.
3. Review every conformance example in DM-LANG-0.1 against the implementation.
4. Add any missing tests for parser errors, source spans, arithmetic edge cases, and verifier invariants.
5. Update project state and handoff with the exact final CI run.
6. Continue improving the implementation only within the specification. Change the specification first if semantics need to change.

## 8. Open decisions intentionally deferred

- LLVM binding/version and native backend.
- WebAssembly backend and runtime.
- Memory/ownership/GC model.
- General error/effect model.
- Concurrency and async semantics.
- Multiple modules, packages, and dependency model.
- License.

Do not expand the first compiler slice to solve these.

## 9. Session completion checklist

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

## 10. Handoff template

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
