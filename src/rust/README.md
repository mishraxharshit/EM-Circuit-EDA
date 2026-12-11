# src/rust: simulation engine and GPU solver

Cargo workspace of EM-Circuit-EDA.

| Crate | Kind | Purpose |
|---|---|---|
| `crates/engine` | library | Circuit engine: SPICE-unit parser, RC solver (Phase 1) |
| `crates/cli` | binary `ecsim` | Command-line simulator on top of `engine` |
| `crates/fdtd` | library | 2D FDTD EM solver: CPU reference, GPU (wgpu), renderer |
| `crates/wavesim` | binary | Live GPU wave simulation in a native window |

```bash
cargo test --workspace
cargo run -p wavesim --release
cargo run -p ecsim -- rc --r 1k --c 1u --tend 5m > rc.csv   # after rc.rs is implemented
```

Design background: [architecture](../../docs/01-overview/architecture.md) and
[ADR 0003](../../docs/05-decisions/0003-own-simulator.md).
