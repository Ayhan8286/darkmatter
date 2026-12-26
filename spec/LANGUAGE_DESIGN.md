# Darkmatter Language Design

**Status:** Design principles draft  
**Normative status:** Non-normative; no stable language syntax or semantics are defined yet.

## 1. Design goals

The language should be:
- Readable by humans and structurally accessible to tools and AI agents.
- Statically typed, with clear and predictable inference rules.
- Safe by default, including explicit resource and concurrency semantics.
- Suitable for application and systems programming.
- Interoperable with existing libraries and platform APIs.
- Precise enough to support independent implementations and conformance tests.

## 2. Questions requiring explicit decisions

These questions must be resolved in the language specification and ADRs before the design is considered stable:

1. **Memory model:** ownership/borrowing, tracing garbage collection, reference counting, regions, or a carefully defined combination?
2. **Mutability:** immutable-by-default or another explicit model?
3. **Type system:** nominal or structural typing; inference boundaries; generics; traits/interfaces; subtyping policy.
4. **Effects:** how I/O, mutation, exceptions, async operations, and capability use are represented.
5. **Errors:** typed result values, checked exceptions, effect-based errors, or another model.
6. **Concurrency:** task model, data-race prevention, cancellation, synchronization, and shared-state rules.
7. **Modules:** package boundaries, visibility, cyclic dependencies, and compilation units.
8. **Metaprogramming:** macros, compile-time evaluation, reflection, and their security implications.
9. **Unsafe and FFI:** explicit boundaries, contracts, and verification expectations.
10. **Compatibility:** editions, semantic versioning, ABI, and deprecation rules.

## 3. Draft principles

- Prefer explicit behavior over surprising implicit conversions.
- Make authority and side effects visible.
- Keep diagnostics precise and actionable.
- Separate language semantics from backend implementation details.
- Provide escape hatches only with clear boundaries and documented risks.
- Do not make syntax decisions before the underlying semantics are understood.

## 4. Example status

Examples in this repository are illustrative sketches only. They are not valid-program guarantees and must not be used to infer settled grammar or semantics.

## 5. Stability policy

A language feature is not stable until:
- Its syntax and semantics are specified.
- Its type and error behavior are defined.
- Positive and negative conformance tests exist.
- Its interactions with safety, concurrency, and target backends are documented.


## 6. v0.1 specification status

The initial normative language subset is now defined in `V0.1_LANGUAGE_SPEC.md` (DM-LANG-0.1), with a grammar extract in `V0.1_GRAMMAR.ebnf.md`. The design questions in this document remain open for the full future language. They must not be mistaken for missing definitions in the narrow v0.1 subset or expanded into v0.1 without a specification revision.
