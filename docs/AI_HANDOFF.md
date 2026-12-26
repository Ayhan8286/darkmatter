# Darkmatter — AI Session Handoff

**Last updated:** 2026-12-26  
**Current stage:** Foundation and architecture definition  
**Active task:** Compiler foundation evaluation  
**Tracking issue:** https://github.com/Ayhan8286/darkmatter/issues/1

This is the durable handoff between ChatGPT chats, other AI models, agents, and human work sessions. Update it at the end of every substantial session.

## 1. Read first

A new assistant must read, in order:
1. `AI_CONTEXT.md`
2. `AGENTS.md`
3. This file
4. `docs/PROJECT_STATE.md`
5. Relevant ADRs, architecture, requirements, language design, and roadmap

Then inspect the live repository, current branch, latest commits, issues, and implementation. Do not rely only on this handoff.

## 2. Project in one paragraph

Darkmatter is an AI-native universal software ecosystem intended to combine a precisely specified language, compiler, runtime/SDK, project Blueprint, AI-agent collaboration layer, developer tooling, package/build system, and staged multi-platform support. Its priorities are AI-native development, universal platform reach, performance, security, reliability, and human control. The project is currently in its documentation/foundation phase; no compiler or runtime has been implemented.

## 3. Non-negotiable constraints

- Do not reduce Darkmatter to only a programming language or AI coding assistant.
- Do not start production implementation on an unselected or throwaway stack.
- Do not casually switch technologies or rewrite foundations.
- Do not treat proposals or examples as accepted design.
- Do not invent implementation status, tests, benchmarks, security guarantees, or supported targets.
- Significant choices require ADRs.
- Keep the first milestone small but end-to-end and architecturally durable.
- Keep the owner informed in clear language and make practical progress.

## 4. Current verified state

- GitHub repository: https://github.com/Ayhan8286/darkmatter
- Default branch: `main`
- Product vision, architecture draft, initial requirements, technology evaluation process, and language design principles are documented.
- Two accepted ADRs record the ecosystem direction and evidence-based technology policy.
- Contribution and initial security policies exist.
- AI continuity files exist at repository root and under `docs/`.
- GitHub issue #1 tracks compiler foundation evaluation.
- No production source code, compiler, runtime, CLI, or CI tests exist yet.
- License remains undecided.

## 5. Active task: compiler foundation

Read:
- `docs/REQUIREMENTS.md`
- `docs/TECHNOLOGY_EVALUATION.md`
- `docs/ARCHITECTURE.md`
- `spec/LANGUAGE_DESIGN.md`
- Issue #1

The task is not simply "choose Rust" or "use LLVM". Compare credible alternatives against requirements. Determine which components should be custom and which should use mature infrastructure. Keep source-language semantics independent of backend details. Publish evidence and an ADR before production implementation depends on the decision.

## 6. Session completion checklist

At the end of meaningful work:
- [ ] State exactly what changed.
- [ ] Record exact commit, PR, issue, and branch references.
- [ ] Record tests/checks run and their actual results.
- [ ] Update `docs/PROJECT_STATE.md`.
- [ ] Update this handoff with the current active task and next action.
- [ ] Update roadmap checkboxes only for completed, verified work.
- [ ] Add ADRs for accepted architectural decisions.
- [ ] Update `AI_CONTEXT.md` if project direction or important decisions change.
- [ ] Explicitly list unresolved questions and blockers.
- [ ] Do not mark unimplemented features as complete.

## 7. Current next action

Continue issue #1: perform the technology evaluation for the production compiler foundation. Research credible options, compare them against the project requirements, and produce an evidence-backed recommendation. Do not start a production compiler until the foundational choices are accepted and recorded.

## 8. Handoff template for future sessions

Append a new dated section using this structure:

### YYYY-MM-DD — Session summary
- **Agent/model:** [name if known]
- **Branch:** [branch]
- **Commits/PRs:** [links]
- **Completed:** [verified work]
- **Tests/checks:** [commands and actual outcomes]
- **Decisions:** [ADR links, or "none"]
- **Open questions:** [unresolved items]
- **Blockers:** [blockers, or "none"]
- **Current status:** [what is actually working]
- **Next exact action:** [one concrete next step]

The next assistant should be able to continue from the final "Next exact action" after checking the live repository.

## 9. Update — 2026-12-26 compiler foundation

**Accepted decision:** ADR 0003 selects Rust for compiler/core tooling, a Darkmatter-owned typed semantic IR, and a permanent reference interpreter for verified IR. Code generation stays behind backend interfaces. LLVM is the leading native-backend candidate but is not integrated or version-pinned. MLIR is deferred until justified by concrete requirements.

Read decisions/0003-rust-compiler-core-and-semantic-ir.md, docs/TECHNOLOGY_DECISION_BRIEF.md, and docs/COMPILER_BLUEPRINT.md.

**Important:** No production compiler source code exists yet. The next exact task is to define the smallest coherent language subset and its precise semantics (including integer behavior and diagnostics), then create the Rust workspace and implement lexer → parser → semantic checks → typed IR → verifier → reference interpreter. Keep every step tested and update this handoff.
