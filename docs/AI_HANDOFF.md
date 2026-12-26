# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-26  
**Current stage:** Language specification complete for v0.1 draft; compiler implementation next  
**Active task:** Implement the Rust compiler vertical slice against DM-LANG-0.1 (Issue #3: https://github.com/Ayhan8286/darkmatter/issues/3)

This is the durable handoff between ChatGPT chats, other AI models, agents, and human work sessions. Always inspect the live repository before continuing.

## 1. Read first

1. `AI_CONTEXT.md`
2. `AGENTS.md`
3. `docs/PROJECT_STATE.md`
4. This handoff
5. `decisions/0003-rust-compiler-core-and-semantic-ir.md`
6. `spec/V0.1_LANGUAGE_SPEC.md`
7. `docs/COMPILER_BLUEPRINT.md`
8. Relevant roadmap and issues

Then inspect the current branch, latest commits, source tree, issues, tests, and CI. Do not rely on this file alone.

## 2. Project in one paragraph

Darkmatter is an AI-native universal software ecosystem intended to combine a precisely specified language, compiler, runtime/SDK, project Blueprint, AI-agent collaboration layer, developer tooling, package/build system, and staged multi-platform support. Its priorities are AI-native development, broad platform reach, performance, security, reliability, and human control. The current work is the first real compiler implementation. Language-specification task #2 is complete and closed; implementation is tracked in issue #3.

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

The subset contains:
- Exactly one `fn main() -> i64`.
- One source file, UTF-8.
- ASCII identifiers, decimal i64 literals, and `//` line comments.
- Immutable `let` local bindings, inferred as i64.
- Integer literals, names, parentheses, unary minus, `+`, `-`, `*`, `/`, `%`.
- Left-associative arithmetic with specified precedence.
- Sequential local visibility; no shadowing.
- Checked i64 arithmetic; overflow and division/remainder by zero are runtime errors.
- Truncation-toward-zero division and remainder sign rules.
- Structured diagnostics and UTF-8 byte source spans.

Do not add parameters, multiple functions, booleans, strings, mutation, loops, conditionals, generics, async, concurrency, heap model, or FFI in the first slice. These are outside v0.1.

## 5. Actual implementation status

At last inspection:
- Architecture, ADRs, requirements, compiler blueprint, and language specification are committed.
- No Rust workspace or compiler source exists.
- No lexer/parser/semantic checker/IR/interpreter/CLI exists.
- No automated tests or CI workflow exists.
- The assistant container has no `rustc` or `cargo`; therefore it cannot claim local Rust builds or tests. Use Rust-enabled CI or a developer environment and report actual results.

## 6. Next exact implementation plan

Tracking issue: https://github.com/Ayhan8286/darkmatter/issues/3


Build a small Rust workspace or single crate with clear modules. Do not split into many crates prematurely.

Suggested internal modules:
- `source`: source files, byte spans, line/column mapping.
- `diagnostic`: stable diagnostic codes, phase, severity, message, span.
- `lexer`: tokenization and lexical errors.
- `parser`: AST and syntax errors.
- `semantic`: entry-point validation, sequential binding resolution, duplicate/unresolved names.
- `ir`: typed IR and independent verifier.
- `interpreter`: checked i64 operations and runtime failures.
- `main`: minimal CLI for checking and running one source file.

Recommended implementation sequence:
1. Add `Cargo.toml`, toolchain pin, `src/main.rs`, and module skeleton.
2. Implement source spans and diagnostics.
3. Implement lexer and lexer tests.
4. Implement parser/AST and grammar tests.
5. Implement semantic validation and name resolution.
6. Lower to typed IR and implement verifier.
7. Implement reference interpreter with checked arithmetic.
8. Add CLI and end-to-end conformance tests.
9. Add CI using stable Rust, formatting, Clippy, and tests.

Keep all semantics aligned with DM-LANG-0.1. If a rule is ambiguous, amend the spec first and add a conformance case.

## 7. Open decisions intentionally deferred

- LLVM binding/version and native backend.
- WebAssembly backend and runtime.
- Memory/ownership/GC model.
- General error/effect model.
- Concurrency and async semantics.
- Multiple modules, packages, and dependency model.
- License.

Do not expand the first compiler slice to solve these.

## 8. Session completion checklist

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

## 9. Handoff template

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
