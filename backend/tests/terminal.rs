use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;

const DEFAULT_WALLET: &str = "0xD05A1A9E7a0Db557e45803E76449D02e9DAF51c1";
const PROXY_WALLET: &str = "0x7940be40cb4fa58adf710983e90c20fb405b77b6";

fn gamma_events() -> serde_json::Value {
    json!([{
        "tags": [{"slug": "soccer", "label": "Soccer"}, {"slug": "epl", "label": "Premier League"}],
        "markets": [{
            "conditionId": "0xabc", "question": "Arsenal vs Chelsea?", "endDate": "2026-12-20T00:00:00Z",
            "volumeNum": 123.5, "liquidityNum": 42.0, "enableOrderBook": true,
            "outcomes": "[\"Arsenal\", \"Chelsea\"]",
            "clobTokenIds": "[\"111\", \"222\"]",
            "outcomePrices": "[\"0.6\", \"0.4\"]"
        }]
    }])
}

fn hyperliquid(request: &Request) -> serde_json::Value {
    match request.data()["type"].as_str().unwrap_or_default() {
        "outcomeMeta" => json!({
            "outcomes": [
                {"outcome": 66100, "name": "template:sportsContestParticipant2", "description": "participant:Sunderland", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 66101, "name": "template:sportsContestDraw2", "description": "", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 66102, "name": "template:sportsContestParticipant2", "description": "participant:Nottingham Forest", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]}
            ],
            "questions": [
                {"question": 822, "fallbackOutcome": 66099, "namedOutcomes": [66100, 66101, 66102],
                 "description": "competition:English Premier League|participantA:Sunderland|participantB:Nottingham Forest|scheduledStart:20261213-1400|sport:Soccer"}
            ]
        }),
        "spotMetaAndAssetCtxs" => json!([{}, [{"coin": "#661000", "markPx": "0.25", "midPx": "0.246"}]]),
        "l2Book" => json!({
            "coin": "#661000",
            "levels": [
                [{"px": "0.240", "sz": "10"}, {"px": "0.246", "sz": "5"}],
                [{"px": "0.250", "sz": "3"}, {"px": "0.260", "sz": "7"}]
            ]
        }),
        "spotClearinghouseState" => json!({
            "balances": [
                {"coin": "+661000", "token": 0, "total": "12.5", "hold": "0.0", "entryNtl": "0.0"},
                {"coin": "USDC", "token": 0, "total": "36.0", "hold": "0.0", "entryNtl": "0.0"}
            ]
        }),
        "userFills" => json!([
            {"coin": "#661000", "px": "0.24", "sz": "12.5", "side": "B", "time": 1796993000000i64, "hash": "0xfillhash"},
            {"coin": "BTC", "px": "50000", "sz": "0.01", "side": "B", "time": 1796993100000i64, "hash": "0xbtchash"}
        ]),
        _ => json!([]),
    }
}

#[laravel::test]
async fn markets_page_lists_soccer_markets_from_both_venues(app: Application) {
    let _http = fake_client();
    app.get("/")
        .await
        .assert_inertia()
        .component("Terminal/Markets")
        .has_count("markets", 2)
        .equals("address", DEFAULT_WALLET)
        .first("markets", |market| {
            market
                .equals("venue", "polymarket")
                .equals("title", "Arsenal vs Chelsea?")
                .equals("outcomes.0.id", "111")
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn positions_page_combines_venue_positions(app: Application) {
    let _http = fake_client();
    app.get(format!("/positions?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Positions")
        .has_count("positions", 2)
        .first("positions", |position| {
            position.equals("venue", "polymarket").equals("isSoccer", true).etc()
        })
        .etc();
}

#[laravel::test]
async fn trades_page_keeps_only_hip4_outcome_fills(app: Application) {
    let _http = fake_client();
    app.get("/trades")
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .etc();
}

#[laravel::test]
async fn trades_page_fetches_polymarket_trades_with_proxy_wallet(app: Application) {
    let http = client::fake()
        .with("*gamma-api.polymarket.com/events*", gamma_events())
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with("*data-api.polymarket.com/v2/trades*", |request: &Request| {
            let data = if request.url().to_string().contains(&format!("user={PROXY_WALLET}")) {
                vec![polymarket_trade("Arsenal vs Chelsea?", 1796993000)]
            } else {
                vec![]
            };
            json!({
                "data": data,
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            })
        })
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .etc();

    http.assert_sent(|request| {
        let url = request.url().to_string();
        url.contains("/v2/trades") && url.contains(&format!("user={PROXY_WALLET}"))
    });
}

#[laravel::test]
async fn trades_page_follows_pagination_cursor(app: Application) {
    let http = client::fake()
        .with("*gamma-api.polymarket.com/events*", gamma_events())
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with("*data-api.polymarket.com/v2/trades*", |request: &Request| {
            let url = request.url().to_string();
            if url.contains("cursor=cursor-page-2") {
                json!({
                    "data": [polymarket_trade("Second page?", 1796992000)],
                    "pagination": {"limit": 100, "offset": 1, "has_more": false, "next_cursor": null}
                })
            } else {
                json!({
                    "data": [polymarket_trade("First page?", 1796993000)],
                    "pagination": {"limit": 100, "offset": 0, "has_more": true, "next_cursor": "cursor-page-2"}
                })
            }
        })
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 3)
        .etc();

    http.assert_sent(|request| request.url().to_string().contains("cursor=cursor-page-2"));
}

#[laravel::test]
async fn trades_page_falls_back_to_input_address_when_profile_lookup_fails(app: Application) {
    let http = client::fake()
        .with("*gamma-api.polymarket.com/events*", gamma_events())
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            client::response().status(404).json(json!({ "error": "not found" })),
        )
        .with("*data-api.polymarket.com/v2/trades*", |request: &Request| {
            let data = if request.url().to_string().contains(&format!("user={DEFAULT_WALLET}")) {
                vec![polymarket_trade("Arsenal vs Chelsea?", 1796993000)]
            } else {
                vec![]
            };
            json!({
                "data": data,
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            })
        })
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .etc();

    http.assert_not_sent(|request| request.url().to_string().contains(&format!("user={PROXY_WALLET}")));
}

#[laravel::test]
async fn trades_page_flags_closed_soccer_markets_via_event_slug(app: Application) {
    let http = client::fake()
        .with("*gamma-api.polymarket.com/events*", |request: &Request| {
            if request.url().to_string().contains("tag_slug=soccer") {
                gamma_events()
            } else {
                json!([{
                    "slug": "ars-che-closed",
                    "tags": [{"slug": "soccer", "label": "Soccer"}],
                    "markets": []
                }])
            }
        })
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with("*data-api.polymarket.com/v2/trades*", |request: &Request| {
            let data = if request.url().to_string().contains(&format!("user={PROXY_WALLET}")) {
                vec![closed_polymarket_trade(
                    "Closed Arsenal vs Chelsea?",
                    1796993000,
                    "ars-che-closed",
                )]
            } else {
                vec![]
            };
            json!({
                "data": data,
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            })
        })
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .first("trades", |trade| {
            trade
                .equals("venue", "polymarket")
                .equals("title", "Closed Arsenal vs Chelsea?")
                .equals("isSoccer", true)
                .etc()
        })
        .etc();

    http.assert_sent(|request| request.url().to_string().contains("slug=ars-che-closed"));
}

#[laravel::test]
async fn trades_page_does_not_flag_non_soccer_closed_markets(app: Application) {
    let _http = client::fake()
        .with("*gamma-api.polymarket.com/events*", |request: &Request| {
            if request.url().to_string().contains("tag_slug=soccer") {
                gamma_events()
            } else {
                json!([{
                    "slug": "nba-finals-closed",
                    "tags": [{"slug": "basketball", "label": "Basketball"}],
                    "markets": []
                }])
            }
        })
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with(
            "*data-api.polymarket.com/v2/trades*",
            json!({
                "data": [closed_polymarket_trade("Closed NBA Finals?", 1796993000, "nba-finals-closed")],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .first("trades", |trade| {
            trade
                .equals("venue", "polymarket")
                .equals("title", "Closed NBA Finals?")
                .equals("isSoccer", false)
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn trades_page_keeps_closed_trade_unflagged_when_gamma_slug_lookup_fails(app: Application) {
    let _http = client::fake()
        .with("*gamma-api.polymarket.com/events*", |request: &Request| {
            if request.url().to_string().contains("tag_slug=soccer") {
                client::response().json(gamma_events())
            } else {
                client::response().status(500).json(json!({ "error": "boom" }))
            }
        })
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with(
            "*data-api.polymarket.com/v2/trades*",
            json!({
                "data": [closed_polymarket_trade("Closed Arsenal vs Chelsea?", 1796993000, "ars-che-closed")],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 2)
        .has_count("venueErrors", 0)
        .first("trades", |trade| {
            trade
                .equals("venue", "polymarket")
                .equals("title", "Closed Arsenal vs Chelsea?")
                .equals("isSoccer", false)
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn trades_page_skips_settlement_fills_and_enriches_settled_outcomes(app: Application) {
    let http = client::fake()
        .with("*gamma-api.polymarket.com/events*", gamma_events())
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with(
            "*data-api.polymarket.com/v2/trades*",
            json!({
                "data": [polymarket_trade("Arsenal vs Chelsea?", 1796992000)],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with("*api.hyperliquid.xyz/info*", |request: &Request| {
            match request.data()["type"].as_str().unwrap_or_default() {
                "userFills" => json!([
                    {"coin": "#661000", "dir": "Open Long", "px": "0.24", "sz": "12.5", "side": "B", "time": 1796993000000i64, "hash": "0xactive"},
                    {"coin": "#518620", "dir": "Open Long", "px": "0.55", "sz": "10", "side": "B", "time": 1796993200000i64, "hash": "0xsettled"},
                    {"coin": "#518621", "dir": "Settlement", "px": "0", "sz": "10", "side": "A", "time": 1796993300000i64, "hash": "0xsettlementno"},
                    {"coin": "#661001", "dir": "Settlement", "px": "1", "sz": "12.5", "side": "A", "time": 1796993400000i64, "hash": "0xsettlementyes"}
                ]),
                "settledOutcome" => json!({
                    "spec": {"description": "participant:Everton", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                    "question": {
                        "name": "template:sportsContestResult",
                        "description": "competition:English Premier League|participantA:Aston Villa|participantB:Everton|sport:Soccer"
                    }
                }),
                _ => hyperliquid(request),
            }
        })
        .prevent_stray_requests();

    app.get(format!("/trades?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Trades")
        .has_count("trades", 3)
        .has_count("venueErrors", 0)
        .first("trades", |trade| {
            trade
                .equals("venue", "hip4")
                .equals("title", "Aston Villa v Everton")
                .equals("outcome", "Everton")
                .equals("isSoccer", true)
                .etc()
        })
        .etc();

    http.assert_sent(|request| {
        request.data()["type"].as_str() == Some("settledOutcome") && request.data()["outcome"].as_u64() == Some(51862)
    });
}

#[laravel::test]
async fn positions_page_flags_closed_soccer_markets_via_event_slug(app: Application) {
    let _http = client::fake()
        .with("*gamma-api.polymarket.com/events*", |request: &Request| {
            if request.url().to_string().contains("tag_slug=soccer") {
                gamma_events()
            } else {
                json!([{
                    "slug": "ars-che-closed",
                    "tags": [{"slug": "soccer", "label": "Soccer"}],
                    "markets": []
                }])
            }
        })
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with(
            "*data-api.polymarket.com/v2/positions*",
            json!({
                "data": [{
                    "condition_id": "0xdef", "token_id": "999", "event_slug": "ars-che-closed",
                    "title": "Closed Arsenal vs Chelsea?", "outcome": "Arsenal",
                    "current_size": 10.0, "avg_price": 0.5, "current_price": 0.6,
                    "current_value": 6.0, "total_pnl": 1.0
                }],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests();

    app.get(format!("/positions?address={DEFAULT_WALLET}"))
        .await
        .assert_inertia()
        .component("Terminal/Positions")
        .has_count("positions", 2)
        .first("positions", |position| {
            position
                .equals("venue", "polymarket")
                .equals("title", "Closed Arsenal vs Chelsea?")
                .equals("isSoccer", true)
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn trade_page_selects_market_and_loads_initial_book(app: Application) {
    let _http = fake_client();
    app.get("/trade?venue=hip4&market=822&outcome=%23661000")
        .await
        .assert_inertia()
        .component("Terminal/Trade")
        .equals("selectedVenue", "hip4")
        .equals("selectedOutcomeId", "#661000")
        .has("initialBook")
        .etc();
}

#[laravel::test]
async fn invalid_address_falls_back_to_the_default_wallet(app: Application) {
    let _http = fake_client();
    app.get("/positions?address=0x123")
        .await
        .assert_inertia()
        .component("Terminal/Positions")
        .equals("address", DEFAULT_WALLET)
        .etc();
}

#[laravel::test]
async fn polymarket_orderbook_api_returns_sorted_levels(app: Application) {
    let _http = fake_client();
    app.get("/api/terminal/orderbook?venue=polymarket&outcome=111")
        .await
        .assert_ok()
        .assert_json(json!({
            "venue": "polymarket",
            "outcomeId": "111",
            "bids": [{"price": 0.59, "size": 5.0}, {"price": 0.55, "size": 10.0}],
            "asks": [{"price": 0.61, "size": 7.0}, {"price": 0.62, "size": 3.0}]
        }));
}

#[laravel::test]
async fn hip4_orderbook_api_reads_l2_book(app: Application) {
    let _http = fake_client();
    app.get("/api/terminal/orderbook?venue=hip4&outcome=%23661000")
        .await
        .assert_ok()
        .assert_json(json!({
            "venue": "hip4",
            "outcomeId": "#661000",
            "bids": [{"price": 0.24, "size": 10.0}, {"price": 0.246, "size": 5.0}],
            "asks": [{"price": 0.25, "size": 3.0}, {"price": 0.26, "size": 7.0}]
        }));
}

#[laravel::test]
async fn unknown_venue_orderbook_is_not_found(app: Application) {
    let _http = fake_client();
    app.get("/api/terminal/orderbook?venue=nope&outcome=1")
        .await
        .assert_not_found();
}

fn closed_polymarket_trade(title: &str, timestamp: i64, event_slug: &str) -> serde_json::Value {
    json!({
        "condition_id": "0xdef", "token_id": "999", "event_slug": event_slug, "title": title,
        "outcome": "Arsenal", "side": "BUY", "price": 0.5, "size": 10.0,
        "timestamp": timestamp, "transaction_hash": "0xpmtxclosed"
    })
}

fn polymarket_trade(title: &str, timestamp: i64) -> serde_json::Value {
    json!({
        "condition_id": "0xabc", "token_id": "111", "title": title,
        "outcome": "Arsenal", "side": "BUY", "price": 0.5, "size": 10.0,
        "timestamp": timestamp, "transaction_hash": "0xpmtx"
    })
}

fn fake_client() -> impl Sized {
    client::fake()
        .with("*gamma-api.polymarket.com/events*", gamma_events())
        .with(
            "*gamma-api.polymarket.com/public-profile*",
            json!({ "proxyWallet": PROXY_WALLET }),
        )
        .with(
            "*clob.polymarket.com/book*",
            json!({
                "bids": [{"price": "0.55", "size": "10"}, {"price": "0.59", "size": "5"}],
                "asks": [{"price": "0.62", "size": "3"}, {"price": "0.61", "size": "7"}]
            }),
        )
        .with(
            "*data-api.polymarket.com/v2/positions*",
            json!({
                "data": [{
                    "condition_id": "0xabc", "token_id": "111", "title": "Arsenal vs Chelsea?",
                    "outcome": "Arsenal", "current_size": 10.0, "avg_price": 0.5,
                    "current_price": 0.6, "current_value": 6.0, "total_pnl": 1.0
                }],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with(
            "*data-api.polymarket.com/v2/trades*",
            json!({
                "data": [{
                    "condition_id": "0xabc", "token_id": "111", "title": "Arsenal vs Chelsea?",
                    "outcome": "Arsenal", "side": "BUY", "price": 0.5, "size": 10.0,
                    "timestamp": 1796993000, "transaction_hash": "0xpmtx"
                }],
                "pagination": {"limit": 100, "offset": 0, "has_more": false, "next_cursor": null}
            }),
        )
        .with("*api.hyperliquid.xyz/info*", hyperliquid)
        .prevent_stray_requests()
}
