# Adding a venue (template)

1. Create `src/venues/<id>.rs` implementing `Venue` (`src/venues/mod.rs`):
   - `id()` — stable slug, e.g. `"polymarket"`, `"hip4"`
   - `markets()` — discovery, soccer-filtered, normalized to `Market`
   - `order_book(outcome_id)` — normalized `OrderBook` (bids desc, asks asc, top ~20)
   - `positions(address)` — current holdings, normalized `Position`
   - `trades(address)` — historical fills/trades, newest first, normalized `Trade`
2. Put pure parsing in `fn parse_*(&Value) -> ...` helpers + `#[cfg(test)]` cases.
3. Register in `by_id()` in `src/venues/mod.rs`.
4. Add base URLs as `#[env("..._BASE_URL", default = "...")]` in
   `src/config/services.rs::Terminal` — never hardcode in handlers.
5. Feature-test with `laravel::http::client::fake()` (`tests/terminal.rs`).
6. No handler/page changes should be needed: they consume `src/venues/types.rs` only.

## Existing venues

| id | Discovery | Book | Positions | History |
|---|---|---|---|---|
| `polymarket` | Gamma `/events?tag_slug=soccer` | CLOB `/book?token_id=` | Data API `/v2/positions?user=` | `/v2/trades?user=` |
| `hip4` | HL `outcomeMeta` (`sport:Soccer` questions) | HL `l2Book` `#<10*outcome+side>` | HL `spotClearinghouseState` (`+<encoding>`) | HL `userFills` (`#` coins) |
