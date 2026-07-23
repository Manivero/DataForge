# DataForge

A local-first, deterministic platform for inspecting, transforming, visualizing,
and automating work with data in any form — the successor architecture to
tools like CyberChef, built around an immutable data model and an inspectable
Workflow graph rather than a linear recipe.

**This is not a description of a finished product.** It is a working
implementation being built incrementally, in dependency order, directly from
the specification in [`docs/`](./docs). If code and docs ever disagree, that
is a bug in one of the two — see `PROJECT_STATE.md` for how drift is tracked.

## Status

This project is early: Foundation and the first slice of the Core Layer.
See [`PROJECT_STATE.md`](./PROJECT_STATE.md) for exact completion state,
[`DECISION_LOG.md`](./DECISION_LOG.md) for why things are built the way they
are, and [`TECH_DEBT.md`](./TECH_DEBT.md) for known compromises.

## Documentation is the source of truth

`docs/00_VISION.md` through `docs/21_MASTER_PROMPT.md` are the authoritative
specification for this project (copied in-repo so code comments can cite
stable, versioned anchors). Priority order on conflict is defined in
`docs/21_MASTER_PROMPT.md` §C.5 and `docs/08_PLATFORM_GOVERNANCE.md` §1.1.

## Workspace layout

Mirrors `docs/02_ARCHITECTURE.md` §32 exactly:

```
common/            # Cross-cutting value types, zero domain logic
core/               # Core Layer: data-model, storage, command-log
engines/             # Engine Layer: operation, workflow, execution, viewer, plugin, ai
services/             # Service Layer: one façade per Engine + project/workspace/marketplace
app/                   # Application Layer: kernel, workspace-manager, project-system
infrastructure/          # Cross-cutting: event-bus, command-bus, logging, settings, diagnostics
plugin-sdk/                # Public, versioned SDK surface for third-party plugins
ui/                          # TypeScript UI layer (not yet populated — see ui/README.md)
```

Dependency direction is enforced at the crate-boundary level per
`docs/02_ARCHITECTURE.md` §5/§31/§45: a crate MUST NOT depend on a crate that
represents a higher layer, and Engine-to-Engine crates MUST NOT depend on
each other directly.

## Building

Requires Rust ≥ 1.85 (see `Cargo.toml` `[workspace.package].rust-version`;
chosen to match the eventual desktop-shell floor — `DECISION_LOG.md`
DECISION-001).

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
```

## Contributing process

This repo follows `docs/18_DEVELOPMENT_GUIDE.md` and `docs/17_CODE_STANDARDS.md`
in full. In particular: no `unwrap`/`panic` in production code, every public
item documented, and every non-trivial architectural decision recorded either
in `DECISION_LOG.md` (lightweight) or as a formal ADR under `docs/20_ADR/`
(see `docs/20_ADR.md` for when a decision needs the heavier process).
