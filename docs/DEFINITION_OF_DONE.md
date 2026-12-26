# Engineering Definition of Done

A Darkmatter change is complete only when the applicable conditions below are met.

## For design and specification changes
- [ ] The problem and intended outcome are clear.
- [ ] Terms and semantics are unambiguous.
- [ ] Alternatives and consequences are documented for major decisions.
- [ ] Examples and counterexamples are included where useful.
- [ ] Open questions and non-goals are explicit.
- [ ] Related documents and roadmap items are updated.

## For compiler and runtime changes
- [ ] Behavior is covered by automated tests.
- [ ] Invalid inputs and failure cases are tested.
- [ ] Diagnostics preserve useful source context.
- [ ] Safety and security implications are reviewed.
- [ ] Performance impact is measured when material.
- [ ] Public behavior and interfaces are documented.
- [ ] Formatting, linting, and CI checks pass.

## For AI-agent features
- [ ] Tool inputs and outputs are structured and versioned.
- [ ] Permissions follow least privilege.
- [ ] Actions are auditable.
- [ ] Destructive or sensitive operations have approval gates.
- [ ] Untrusted content is not treated as instructions.
- [ ] Failure, retry, and partial-completion behavior is defined.

## For releases
- [ ] Supported targets and limitations are explicit.
- [ ] Build inputs and versions are recorded.
- [ ] Reproducibility is checked.
- [ ] Known security issues and compatibility changes are documented.
- [ ] Release artifacts can be traced to source and build process.
