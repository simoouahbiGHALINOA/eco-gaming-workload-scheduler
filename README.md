# ECO Gaming Workload Scheduler

A deterministic matchmaking scheduler for assigning game parties to compatible
servers while honoring region, game mode, skill bands, dependency readiness,
player capacity, and time windows.

## Run

```powershell
cargo run
```

The sample schedules a ranked party onto a server and prints the selected
server and UTC-minute interval. `TimeWindow` uses minutes since the Unix epoch
with an exclusive end boundary.

## Use the library

Create `MatchRequest` and `GameServer` values, then call `schedule` with the
IDs of prerequisites already completed and the current time. Requests are
prioritized by priority, deadline, enqueue-window start, and ID. A request
depending on another request in the same batch becomes eligible only after its
prerequisite has been assigned. Unassignable requests are returned with a
deferral reason rather than discarded.

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

See [Architecture](docs/architecture.md) and the [project overview](docs/index.html).
