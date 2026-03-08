<!--
SYNC IMPACT REPORT
==================
Version change: [template] → 1.0.0 (initial ratification)

Modified principles:
  - [PRINCIPLE_1_NAME] → I. Simplicity & Readability (new)
  - [PRINCIPLE_2_NAME] → II. No Duplication (new)
  - [PRINCIPLE_3_NAME] → III. Test Coverage (new)
  - [PRINCIPLE_4_NAME] → IV. Rustdoc Documentation (new)
  - [PRINCIPLE_5_NAME] → V. Performance Awareness (new)

Added sections:
  - Core Principles (5 principles)
  - Technology Stack
  - Development Workflow
  - Governance

Removed sections:
  - [SECTION_2_NAME] placeholder → replaced by "Technology Stack"
  - [SECTION_3_NAME] placeholder → replaced by "Development Workflow"

Templates requiring updates:
  ✅ SimRigAutoLauncher/.specify/templates/plan-template.md
     - Constitution Check section aligns: gates cover simplicity, test coverage,
       rustdoc, and performance goals fields already present.
  ✅ SimRigAutoLauncher/.specify/templates/spec-template.md
     - Success Criteria section already includes measurable outcome slots;
       no mandatory additions required.
  ✅ SimRigAutoLauncher/.specify/templates/tasks-template.md
     - Polish phase already includes documentation and performance tasks;
       aligns with principles IV and V.

Deferred TODOs:
  - None. All placeholders resolved.
-->

# SimRig Auto Launcher Constitution

## Core Principles

### I. Simplicity & Readability

Code MUST be written for the reader, not the writer. Every module, function, and type
MUST have a single, obvious responsibility. Complex or clever solutions MUST be rejected
in favour of the simplest correct implementation, even at the cost of minor verbosity.

Rules:
- Functions MUST do one thing. If a function needs a comment to explain what it does,
  it MUST be split or renamed.
- Variable and function names MUST be descriptive and self-documenting; abbreviations
  are only acceptable for universally understood terms (e.g., `id`, `url`).
- Nesting depth MUST NOT exceed 3 levels without documented justification in a code
  comment at the site of the violation.
- YAGNI (You Aren't Gonna Need It) applies: code MUST NOT be written for hypothetical
  future requirements.

**Rationale**: The developer is learning Rust. Readable code accelerates learning,
reduces review burden, and makes bugs easier to spot.

### II. No Duplication

Identical or near-identical logic MUST NOT appear in more than one place in the codebase.
Before adding any new function or type, the contributor MUST check whether an equivalent
already exists and reuse or generalise it.

Rules:
- Logic that appears twice MUST be extracted into a shared function or module.
- Data structures representing the same concept MUST NOT be defined separately per
  module; a single canonical type MUST be defined and imported.
- Constants and magic numbers MUST be named and defined once in a central location
  (e.g., a `constants` module or top of the relevant file).

**Rationale**: Duplication hides bugs (a fix applied in one copy is missed in another)
and inflates cognitive load when learning a new codebase.

### III. Test Coverage

Every public function and every non-trivial code path MUST have at least one automated
test. Tests MUST be written in the same file as the code under test (Rust `#[cfg(test)]`
module) unless they require external I/O, in which case they belong in `tests/`.

Rules:
- Unit tests MUST be written alongside the implementation using `#[cfg(test)]` modules.
- Integration tests that exercise USB detection, process launching, or OS APIs MUST
  live under `tests/`.
- `cargo test` MUST pass with zero failures before any commit is considered complete.
- Test names MUST describe the behaviour being verified, not the function name
  (e.g., `detects_device_when_vid_pid_match`, not `test_detect`).
- Tests for error paths and edge cases (device not found, process already running) are
  REQUIRED, not optional.

**Rationale**: Automated tests give a learner immediate, precise feedback on whether
their mental model of the code is correct, and prevent regressions as the codebase grows.

### IV. Rustdoc Documentation

Every public item (function, struct, enum, trait, module) MUST have a rustdoc comment
(`///`) that follows the conventions of the [rustdoc book](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html).

Rules:
- The first line of every `///` comment MUST be a single-sentence summary ending with
  a period, written in the third person (e.g., "Returns the USB vendor ID for this device.").
- Where applicable, comments MUST include sections using the standard headings:
  `# Arguments`, `# Returns`, `# Errors`, `# Panics`, `# Examples`.
- `# Examples` MUST include at least one ```` ```rust ```` code block that compiles
  (verified via `cargo test --doc`).
- Private helpers do not require rustdoc but MUST have an inline `//` comment if their
  purpose is not immediately obvious from the name alone.
- `cargo doc --no-deps` MUST produce zero warnings before a feature is considered done.

**Rationale**: Writing rustdoc is an active learning exercise. It forces the author to
articulate what a function does and exposes gaps in understanding before they become bugs.

### V. Performance Awareness

The application MUST start within 2 seconds of OS login on a mid-range Windows 11 PC.
Device polling and process-launch operations MUST NOT block the main thread for more
than 100 ms. Memory usage at idle MUST remain below 30 MB.

Rules:
- Blocking I/O and OS calls MUST be measured and documented in code comments when they
  occur on the critical path.
- Busy-wait loops are PROHIBITED; use OS event APIs or async mechanisms for device
  detection.
- Unnecessary heap allocations in hot paths (polling loops) MUST be avoided; prefer
  stack allocation or pre-allocated buffers.
- Performance regressions detected during manual testing MUST be logged as issues
  before being merged.

**Rationale**: AutoLauncher runs at system startup and must not degrade the user's
sim-rig boot experience. Clear numeric targets make compliance testable.

## Technology Stack

This section records non-negotiable technology choices. Amendments require a MAJOR
version bump to this constitution.

- **Language**: Rust (edition 2024). No other language may be introduced without a
  constitutional amendment.
- **Target platform**: Windows 11 (x86-64). Cross-platform support is out of scope
  unless explicitly added via amendment.
- **External dependencies**: Dependencies MUST be introduced only when they solve a
  problem that cannot be solved with reasonable effort using the standard library or
  already-present crates. Each new dependency MUST be justified in the PR description.
- **Build tool**: Cargo. No custom build scripts unless required by a system integration
  (e.g., Windows resource files for the application icon).
- **Formatting**: `cargo fmt` MUST be run and produce no diffs before any commit.
- **Linting**: `cargo clippy -- -D warnings` MUST pass before any commit.

## Development Workflow

- Features MUST be developed on a named branch per the speckit workflow
  (`speckit.specify` → `speckit.plan` → `speckit.tasks` → `speckit.implement`).
- Every task in `tasks.md` MUST be committed as an atomic unit; a task is complete only
  when `cargo test`, `cargo fmt`, `cargo clippy`, and `cargo doc` all pass.
- No force-pushes to `main`. All merges MUST go through a pull request with at least a
  self-review checklist confirming compliance with this constitution.
- The `SimRigAutoLauncher/` directory is a planning workspace only; no Rust source code
  lives there.

## Governance

This constitution is the highest-priority document in the project. In any conflict
between this document and another practice, the constitution takes precedence.

**Amendment procedure**:
1. Open a GitHub issue or PR describing the proposed change and its rationale.
2. Update `constitution.md` with the new content.
3. Increment the version number per the semantic versioning policy below.
4. Propagate any required changes to spec, plan, and tasks templates.
5. Update `LAST_AMENDED_DATE` to the date of the change.

**Versioning policy**:
- MAJOR: A principle is removed, fundamentally redefined, or its scope reduced in a
  way that makes previously compliant code non-compliant (or vice versa).
- MINOR: A new principle or section is added, or materially expanded guidance is added
  to an existing principle.
- PATCH: Wording clarifications, typo fixes, or non-semantic refinements that do not
  change the intent of any principle.

**Compliance review**: Before closing any feature PR, the author MUST verify each
principle is met. The PR description MUST include a constitution compliance checklist.

**Version**: 1.0.0 | **Ratified**: 2026-03-08 | **Last Amended**: 2026-03-08