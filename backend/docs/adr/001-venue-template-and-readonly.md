# ADR 001 — One `Venue` trait per venue; read-only v1

## Context

Terminal must grow to new venues without page handlers knowing venue APIs.
Venues differ structurally: Polymarket = Gamma markets + Data-API wallet rows +
CLOB book keyed by `token_id`; HIP-4 = `outcomeMeta` questions/outcomes +
`l2Book` keyed by `#encoding` + spot balances/fills.

## Decision

- `src/venues/types.rs`: normalized, serializable structs (`Market`,
  `MarketOutcome`, `OrderBook`, `Level`, `Position`, `Trade`).
- `src/venues/mod.rs`: `Venue` trait (boxed futures, no extra crate), `by_id`
  registry, `is_valid_address`, `VenueError`.
- `src/venues/<venue>.rs`: one module per venue = template instance.
- Pages/handlers only consume normalized types; venue failure degrades to an
  `venueErrors` prop, never a 500 for the whole page.
- v1 is read-only: no placement, no custody, no private keys in browser/server.

## Consequences

- Adding a venue = new module + one registry line + soccer filter if applicable.
- HIP-4 historical fills for settled outcomes can't be proven soccer from live
  `outcomeMeta` (settled rows are dropped) → `isSoccer` reflects *current* meta;
  UI discloses this instead of silently dropping history.
  Superseded by ADR 002 for trade history: settled fills are enriched via
  `settledOutcome`; the `isSoccer=false` fallback applies only when that lookup fails.
- Live book = 2s REST polling (PM CLOB `GET /book`, HL `l2Book`); WS is a
  drop-in replacement behind the same `order_book()` trait method.
