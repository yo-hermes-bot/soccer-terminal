# ADR 002 — Historical trade metadata: PM proxy wallet + Gamma closed tags, HIP-4 `settledOutcome`

Supersedes the HIP-4 consequence bullet in ADR 001 ("settled fills can't be proven soccer").

## Context

Trade history is mostly *closed* markets, but both venues only expose convenient
metadata for *active* ones:

- Polymarket Data API keys rows by the account's `proxyWallet`, not the signer
  EOA the wallet connects with. Querying the EOA returns empty lists.
- Polymarket Gamma active-soccer event listing misses closed soccer markets.
- HIP-4 `outcomeMeta` drops settled outcomes, so fills for settled games have
  no title/outcome label/sport flag.

Verified live (2026-12-11, wallet `dosai`): PM proxy has 41 trades / 4
positions where the EOA has none; all 18 settled HIP-4 outcome coins in the
wallet's fills resolve via `settledOutcome` and are soccer.

## Decision

- **Polymarket**: resolve `proxyWallet` once per request via Gamma
  `GET /public-profile?address=`; fall back to the input address on failure.
  Classify closed markets by grouping rows by `event_slug` and reading Gamma
  `/events?slug=` tags (`soccer`), capped at 50 distinct lookups, alongside the
  existing active-token fast path.
- **HIP-4**: for fill outcomes missing from `outcomeMeta`, enrich per distinct
  outcome (cap 50) via `POST /info {"type":"settledOutcome","outcome":<id>}` —
  `spec.description` gives the participant label, `question.description` pipe
  fields give `participantA/participantB/sport/competition`. Sport matcher is
  substring-based (`soccer`|`football`, case-insensitive) because upstream
  emits both `sport:Soccer` and `sport:football/soccer`.
- **HIP-4 settlement fills** (`dir == "Settlement"`, px = payout 0/1) are not
  trades and are excluded from trade history.

## Consequences

- Enrichment failures degrade per-row/per-outcome to the previous fallback
  (`HIP-4 outcome #<id>`, `isSoccer=false`); a metadata outage never empties
  the page or adds a venue error.
- `/trades` latency grows by ~1 Gamma profile call + ≤50 tiny lookups per
  venue on first load. Acceptable for a read-only terminal; caching is the
  upgrade path if this hurts.
- No storage: metadata is re-derived per request. Settled HIP-4 outcomes are
  immutable once settled, so a future cache would be safe — not built now
  (avoid speculative infra).
