# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Purpose

AutoLauncher is a Rust application for auto-launching applications on a sim rig (simulation racing setup). The project is in early development — `src/main.rs` is currently a stub.

## Build & Run Commands

```bash
cargo build              # Debug build
cargo build --release    # Release build
cargo run                # Build and run
cargo test               # Run all tests
cargo test <test_name>   # Run a single test
cargo clippy             # Lint
cargo fmt                # Format code
```

## Architecture

- **`src/main.rs`** — Entry point (currently a stub)
- **`Cargo.toml`** — Package manifest, Rust edition 2024, no external dependencies yet
- **`SimRigAutoLauncher/`** — Speckit spec-driven development workspace (planning artifacts, not Rust source)

## Speckit Workflow (SimRigAutoLauncher/)

The `SimRigAutoLauncher/` directory contains a spec-driven development workflow with Claude slash commands. These are used to drive feature planning and implementation in phases:

| Command | Purpose |
|---|---|
| `/speckit.specify` | Create a feature spec from a requirement |
| `/speckit.analyze` | Analyze an existing spec |
| `/speckit.clarify` | Resolve unknowns in a spec |
| `/speckit.plan` | Generate implementation plan (plan.md, data-model.md, contracts/) |
| `/speckit.tasks` | Break plan into tasks.md |
| `/speckit.checklist` | Generate verification checklists |
| `/speckit.implement` | Execute tasks from tasks.md in order |
| `/speckit.constitution` | Review/update project constitution |
| `/speckit.taskstoissues` | Convert tasks to GitHub issues |

**Workflow order**: `specify` → `clarify` → `plan` → `tasks` → `checklist` → `implement`

The PowerShell scripts in `SimRigAutoLauncher/.specify/scripts/powershell/` manage workflow state (feature branch detection, path resolution, agent context updates). The `check-prerequisites.ps1` script validates that required artifacts exist before each phase. All scripts must be run from the repo root.

Feature work is branch-based: each feature branch maps to a directory under `SimRigAutoLauncher/` containing its spec artifacts (`spec.md`, `plan.md`, `tasks.md`, `research.md`, `data-model.md`, `contracts/`, `checklists/`).
