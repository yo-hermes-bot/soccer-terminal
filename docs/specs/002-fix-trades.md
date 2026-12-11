# 002 — Fix trades page (PM proxy wallet, closed-market soccer flags, HIP-4 settled metadata)

Status: done · Branch: `spec/002-fix-trades` (based on `spec/001-soccer-terminal`, stacked PR — app not yet on `main`) · Issue: https://github.com/yo-hermes-bot/soccer-terminal/issues/2 · Commits: `a546893`, `2eff588`, `dd0d399`, `7826467`, `055803a`

## Goal

`/trades` with the soccer-only filter ON shows the wallet's real Polymarket + HIP-4 soccer trades with titles/outcomes, matching https://share.xyz/dosai/history. Filter OFF shows the same history plus any non-soccer trades, also enriched.

Acceptance (default wallet `0xD05A…51c1`, live):
- Soccer ON: PM trades present (41 raw trade rows at probe time) and HIP-4 soccer fills present with real titles (e.g. `Aston Villa v Everton`, outcome `Everton`).
- Soccer OFF: no bare `HIP-4 outcome #<id>` titles for outcomes resolvable via `settledOutcome`.
- No venue error banner on load.

## Root causes (verified live 2026-12-11, see issue #2)

1. PM Data API queried with signer EOA instead of `proxyWallet` (`0x7940…77b6` for `dosai`) → empty trades/positions.
2. PM `isSoccer` set only from active Gamma soccer events (`active=true&closed=false&limit=20`) → closed-market trades misflagged.
3. HIP-4 settled outcomes absent from `outcomeMeta` → fallback titles, `isSoccer=false`. `settledOutcome` info call returns full metadata for settled outcomes.
4. HIP-4 sport matcher `== "soccer"` misses `sport:football/soccer`.
5. HIP-4 `dir == "Settlement"` fills (px 0/1 payout) shown as trades.

## Tasks

- [x] T1 Polymarket proxy-wallet resolution + cursor pagination — commit: `a546893` (taker_only=false: 45 live rows vs 41 taker-only default)
  - Resolve `user` via Gamma `GET /public-profile?address=<input>` → `proxyWallet`; fall back to input address on any failure (profile miss/error must not fail the page — degrade to today's behaviour).
  - Use resolved wallet for `/v2/trades` and `/v2/positions` (same bug, `/positions` page).
  - Paginate `/v2/trades` with `next_cursor` until `has_more == false`, cap 500 rows (stop silently at cap).
  - Check `taker_only=false` vs default row count live; keep default unless maker rows are being lost — record finding in a code comment only if non-obvious.
  - Tests: feature fake asserts trades fetched with proxy wallet; pagination follows cursor.
- [x] T2 Polymarket soccer classification for closed markets — commit: `2eff588`
  - Fast path unchanged: active soccer `token_id`s.
  - For trade/position rows not in fast path: group by `event_slug`, fetch Gamma `/events?slug=<slug>` (cap distinct lookups at 50), `isSoccer = tags[].slug contains "soccer"`.
  - Lookup failure for one slug → `isSoccer=false` for those rows (never fail the venue).
  - Shared helper used by both `trades()` and `positions()`.
  - Tests: closed soccer event slug → `isSoccer=true`, non-soccer slug → `false`, Gamma failure → `false` without venue error.
- [x] T3 HIP-4 settled-outcome enrichment, sport matcher, settlement-fill filter — commit: `dd0d399`
  - Sport matcher: case-insensitive `contains("soccer") || contains("football")` in both question and standalone-outcome paths of `build_index`.
  - In `trades()`: collect distinct outcome ids from `#` fills missing from index labels; for each (cap 50) call `{"type":"settledOutcome","outcome":<id>}`; build label from `spec.description` (`participant:X` → X; empty + Draw template/`sportsContestDraw` name → `Draw`; else sideSpecs name) and title from `question.description` pipe fields (`participantA v participantB`, fallback `HIP-4 outcome #<id>`); soccer iff sport pipe-field matches matcher.
  - Skip fills with `dir == "Settlement"`.
  - `settledOutcome` null/error → keep current fallback behaviour for that outcome only.
  - Tests: unit coverage for settled-label derivation + sport matcher variants (`Soccer`, `football/soccer`, `Football`); feature test counts only non-settlement outcome fills.
- [x] T4 Frontend + docs truthfulness — commit: `7826467`
  - `TradesTable`: keep default soccer ON (backend now classifies correctly). Show counts (`N soccer · M total`) so an empty filter result is explainable. No other UI change.
  - Update `docs/specs/001-soccer-terminal.md` "Verified live-API facts" + ADR 001 consequence line that settled fills are unclassifiable — superseded by ADR 002.
- [x] T5 Verification + PR — commit: _see Verification below_
  - `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm run types:check`, `npm run build` all pass.
  - Live smoke: run server, `GET /trades` for default wallet; record counts (PM/HIP-4 rows, soccer-flagged rows, bare-title rows) in this spec.
  - Push branch, open stacked PR against `spec/001-soccer-terminal` base, `Fixes #2`. Never merge to `main`.

## Verification (2026-12-11)

- `cargo test` — 31 passed (14 unit, 16 feature, 1 api); `cargo clippy --all-targets` clean; `cargo fmt --check` clean.
- `npm run types:check`, `npm run build` — pass. (`npm run check` fails only on pre-existing `.opencode/opencode.jsonc` formatting.)
- Live `/trades` smoke (default wallet, Inertia props): **80 trades — Polymarket 45, HIP-4 35; all 80 `isSoccer=true`; 0 bare `HIP-4 outcome #…` titles; `venueErrors=[]`.** HIP-4 titles incl. `Aston Villa v Everton`, `Brentford v Arsenal`, `England v Spain` (settled enrichment); PM rows incl. taker+maker fills (45 with `taker_only=false` vs 41 default). HIP-4 count reconciles: 51 `#` fills − 16 `Settlement` fills = 35.
- Post-smoke fixup `055803a`: participant-less HIP-4 questions (tournament winner) titled by competition instead of `? v ?` — unit-tested; counts unchanged.
- Known cost: first `/trades` load ~11–17s live (sequential per-event/per-outcome enrichment lookups, capped at 50 each). Not parallelized in this PR (no `futures` dep); caching/parallel lookup is the follow-up if it hurts (see ADR 002).

## Non-goals

- Persisting an outcome-metadata cache/DB (settledOutcome is a cheap per-outcome read; revisit only if latency becomes a problem).
- Order placement, auth changes, new venues.
