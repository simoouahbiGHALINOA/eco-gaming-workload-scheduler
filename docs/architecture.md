# Architecture

The crate is a pure Rust scheduling core with no I/O or runtime dependency.
Callers supply the current UTC minute, queued match requests, server inventory,
and completed prerequisite IDs; the scheduler returns time-bounded assignments
and explicit deferrals.

## Scheduling model

- Each match request specifies its region, game mode, acceptable skill band,
  party size, priority, duration, eligible window, and prerequisite IDs.
- Each game server specifies supported modes, region, skill band, player
  capacity, and availability window.
- A server is eligible only when its region and mode match and the skill bands
  intersect. The full party must fit the server capacity.
- Scheduling uses half-open time intervals. Overlapping matches share capacity
  only up to the configured player limit; otherwise the next feasible interval
  is found after current assignments finish.
- Requests are considered in descending priority, then earliest deadline,
  earliest window start, and stable ID order. A dependent request is considered
  again after prerequisites scheduled in the same batch.
- Unknown dependencies and malformed inputs fail validation. Known but
  unfinished dependencies and requests without a compatible free interval are
  returned as deferred work.

## Boundaries

Time is represented as integer UTC minutes since the Unix epoch to keep
decisions deterministic and make clock ownership explicit to the caller. This
library does not provision servers, persist queue state, or communicate with
matchmaking services; those belong in adapters around the scheduling core.
