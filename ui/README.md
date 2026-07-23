# UI Layer (TypeScript)

Not yet populated. Per `docs/02_ARCHITECTURE.md` §1 (Assumption 3) and §5,
the UI Layer is TypeScript, communicates with the Application Layer
exclusively over IPC, and never imports Core/Engine/Service/Application Rust
crates directly — so it isn't a Cargo workspace member and won't appear in
`Cargo.toml`.

Per the mandated implementation order (Foundation → Core → Storage → Project
System → Workflow Engine → **Viewer System** → ...), this directory is
intentionally scaffolded-but-empty until the Viewer System milestone, to
avoid dead frontend tooling nobody is using yet.

Planned layout when populated (`docs/02_ARCHITECTURE.md` §32):

```
ui/framework/         # UI Framework shell, IPC client
ui/viewers/            # Viewer rendering surfaces (Hex, Text, Structured, ...)
ui/workflow-editor/      # Graph canvas rendering surface
ui/panels/                # Sidebar / Inspector / Bottom Panel / Status Bar
```
