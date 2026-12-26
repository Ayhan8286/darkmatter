# Contributing to Darkmatter

Darkmatter is in its foundation stage. Contributions should make the project more precise, testable, and maintainable.

## Before changing core behavior

1. Read the project vision, architecture, language design draft, and relevant ADRs.
2. Identify the requirement or issue the change addresses.
3. For a significant architectural choice, write an ADR before implementation.
4. State assumptions and unresolved questions rather than presenting guesses as facts.

## Change guidelines

- Keep changes focused and explain their purpose.
- Add or update tests with implementation changes.
- Preserve source locations and actionable diagnostics in compiler work.
- Document externally visible behavior.
- Do not add credentials, tokens, private keys, or personal data.
- Do not introduce a dependency without explaining why it is needed and reviewing its maintenance and security posture.
- Do not change a foundational technology without a superseding ADR.

## Proposed workflow

1. Open or select an issue.
2. Describe the intended behavior and acceptance criteria.
3. Implement the smallest complete change.
4. Run formatting, tests, and relevant checks.
5. Update documentation and examples.
6. Submit a pull request describing design choices, tests, and known limitations.

## Current project status

The repository is primarily design documentation. There is not yet a stable language specification or production compiler. Treat examples and draft syntax as illustrative until conformance tests establish otherwise.
