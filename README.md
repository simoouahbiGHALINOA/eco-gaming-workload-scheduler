# eco-gaming-workload-scheduler

A bounded workload scheduler with deadline, priority, and dependency-aware selection.

## Domain

This repository implements game operations behavior around sessions and game-event records.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Architecture

- Typed Rust domain model
- Explicit error types
- Deterministic selection or integrity logic
- Unit tests
- GitHub Actions CI
