# 001 — Soccer terminal (Polymarket + HIP-4)

Status: done · Branch: `spec/001-soccer-terminal` · Commits: `845db70`, `c2533cb`

## Goal

Simple read-only web terminal:

1. Historical trades for a wallet
2. Current positions for a wallet
3. Trading page with live (polled) order book per outcome
4. Connect wallet (injected `window.ethereum`) + paste-address fallback

Scope: **soccer markets only** on Polymarket and HIP-4 (Hyperliquid outcomes).
Default wallet: `0xD05A1A9E7a0Db557e45803E76449D02e9DAF51c1` (`DEFAULT_WALLET` env).

## Non-goals (v1) — pushback

- **No order placement / signing.** Server-side signing would be custodial key
  risk; Polymarket CLOB trading and HL `/exchange` both need wallet-signed
  requests. Trading page shows book + ticket preview only.
  Refs: https://docs.polymarket.com/trading/overview ·
  https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint
- **No WebSocket streaming in v1.** Order book polls REST every 2s.
  Upgrade path: PM `wss://ws-subscriptions-clob.polymarket.com/ws/market`,
  HL `wss://api.hyperliquid.xyz/ws` (`l2Book` subscription).

## Verified live-API facts (2026-12-11)

- Polymarket Data API **v1 retired** → use `https://data-api.polymarket.com/v2/...`
  (`data` + `pagination` envelope). Gamma: `gamma-api.polymarket.com/events?tag_slug=soccer`.
  CLOB book: `clob.polymarket.com/book?token_id=...`.
  Sample wallet returned **empty** PM positions/trades on v2 when queried by signer
  EOA (proxy-wallet keying) — superseded by ADR 002: resolve `proxyWallet` via Gamma
  `/public-profile` and query it; closed markets classified via Gamma `/events?slug=` tags.
- HIP-4: `POST api.hyperliquid.xyz/info` `{"type":"outcomeMeta"}` → soccer =
  `questions[]` whose pipe-description has `sport:Soccer`; named outcomes map to
  participant labels. Coin encoding `#(10*outcome+side)`, balance token `+<encoding>`.
  Book: `{"type":"l2Book","coin":"#661000"}`. Positions = `spotClearinghouseState`
  (`+encoding` balances > 0). History = `userFills`, keep `#` coins only.
  Settled outcomes drop from `outcomeMeta` — superseded by ADR 002 for trade history:
  fills missing from live meta are enriched via `settledOutcome` (title/label/`sport`
  pipe fields; `soccer`|`football` matcher, case-insensitive) and `Settlement` fills
  are excluded; `isSoccer=false` + `HIP-4 outcome #<id>` fallback only if that lookup fails.

## Venue template (adding a venue)

See `docs/venues/README.md`. Each venue = one module implementing the `Venue`
trait in `src/venues/mod.rs` returning normalized `Market` / `OrderBook` /
`Position` / `Trade` (`src/venues/types.rs`), registered in `src/venues/mod.rs::by_id`.

## Tasks

- [x] T1 Venue template: types, trait, registry, address validation — `845db70`
- [x] T2 Polymarket venue: Gamma soccer markets, v2 positions/trades, CLOB book — `845db70`
- [x] T3 HIP-4 venue: outcomeMeta soccer questions, l2Book, spot positions, userFills — `845db70`
- [x] T4 Handlers/routes: `/`, `/trade`, `/positions`, `/trades`, `GET /api/terminal/orderbook` — `845db70`
- [x] T5 Frontend: layout, wallet connect, market/orderbook/positions/trades components, polling hook — `c2533cb`
- [x] T6 Tests (unit parsing + feature with HTTP fake) and venue-template docs — `c2533cb`

## Verification

- `cargo test` — 15 passed (6 unit, 8 feature, 1 api); `cargo clippy --all-targets` clean after fix; `cargo fmt --check` ok
- `npm run types:check`, `npm run build` — pass (`npm run check` fails only on pre-existing `.opencode/opencode.jsonc` formatting)
- Live smoke (2026-12-11): `/`, `/trade?venue=hip4&market=822&outcome=%23661000`, `/positions`, `/trades`, and both orderbook APIs returned 200 with real data. Sample wallet: PM positions/trades empty on v2, HL spot holds USDC only → positions page honestly empty; trades page carries real HIP-4 fills.
- Note: first run needs `cargo run -- key:generate` (Inertia session encryption).
- Browser fix (agent-browser, live): Gamma `/events` at `limit>=~100` returns `406 gzip_required`, at `limit=50` hangs >30s, and a forced `Accept-Encoding: gzip` header returns raw compressed bytes that fail JSON decode. Fix: `limit=20` + no manual header — home loads in ~3s with both venues and no error banner.
- Browser verification (agent-browser): home renders Polymarket + HIP-4 soccer markets; PM outcome click → trade page with live book (best bid 0.033 / ask 0.034, UPDATED timestamp from 2s polling); `/positions` honestly empty for sample wallet; `/trades` soccer-only filter hides unclassifiable settled HIP-4 fills until unchecked; Connect wallet without an injected provider shows "No injected wallet found. Paste an address instead."; paste invalid → "Invalid Ethereum address."; paste valid → stored in localStorage + URL gains `?address=…`.
