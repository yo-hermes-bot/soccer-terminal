use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::{Fut, Venue, VenueError, as_f64, ensure_valid_address, is_valid_address};
use crate::config::services::Terminal;
use crate::venues::types::{Level, Market, MarketOutcome, OrderBook, Position, Trade};

pub struct Polymarket;

fn config() -> Terminal {
    laravel::config().section::<Terminal>().clone()
}

async fn get_json(base: &str, path: &str, query: Value) -> Result<Value, VenueError> {
    let response = client::base_url(base)
        .get(path)
        .query(query)
        .accept_json()
        // NOTE: no manual Accept-Encoding — Gamma 406s large pages without gzip,
        // but a forced gzip header bypasses client decompression. `limit=20`
        // on /events (below) stays under that threshold and returns plain JSON.
        .timeout(10.seconds())
        .ensure_successful()
        .await?;
    Ok(response.json()?)
}

fn str_array(value: &Value) -> Vec<String> {
    value
        .as_str()
        .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
        .unwrap_or_default()
}

fn parse_markets(events: &Value) -> Vec<Market> {
    let mut markets = Vec::new();
    for event in events.as_array().cloned().unwrap_or_default() {
        let competition = event["tags"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .find(|tag| tag["slug"] != "soccer")
            .and_then(|tag| tag["label"].as_str().map(str::to_string));
        for market in event["markets"].as_array().cloned().unwrap_or_default() {
            let labels = str_array(&market["outcomes"]);
            let token_ids = str_array(&market["clobTokenIds"]);
            let prices = str_array(&market["outcomePrices"]);
            let outcomes: Vec<MarketOutcome> = labels
                .iter()
                .zip(&token_ids)
                .enumerate()
                .map(|(i, (label, id))| MarketOutcome {
                    id: id.clone(),
                    label: label.clone(),
                    price: prices.get(i).and_then(|p| p.parse().ok()),
                })
                .collect();
            if outcomes.is_empty() || market["enableOrderBook"] == false {
                continue;
            }
            markets.push(Market {
                venue: "polymarket".into(),
                id: market["conditionId"].as_str().unwrap_or_default().to_string(),
                title: market["question"].as_str().unwrap_or_default().to_string(),
                competition: competition.clone(),
                ends_at: market["endDate"].as_str().map(str::to_string),
                volume: as_f64(&market["volumeNum"]).or_else(|| as_f64(&market["volume"])),
                liquidity: as_f64(&market["liquidityNum"]).or_else(|| as_f64(&market["liquidity"])),
                outcomes,
            });
        }
    }
    markets
}

fn parse_book(value: &Value, outcome_id: &str) -> OrderBook {
    let levels = |key: &str, descending: bool| {
        let mut levels: Vec<Level> = value[key]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|level| {
                Some(Level {
                    price: as_f64(&level["price"])?,
                    size: as_f64(&level["size"])?,
                })
            })
            .collect();
        levels.sort_by(|a, b| {
            if descending {
                b.price.partial_cmp(&a.price).unwrap_or(std::cmp::Ordering::Equal)
            } else {
                a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal)
            }
        });
        levels.truncate(20);
        levels
    };
    OrderBook {
        venue: "polymarket".into(),
        outcome_id: outcome_id.into(),
        bids: levels("bids", true),
        asks: levels("asks", false),
    }
}

async fn proxy_wallet(address: &str) -> String {
    let cfg = config();
    match get_json(
        &cfg.polymarket_gamma_url,
        "/public-profile",
        json!({ "address": address }),
    )
    .await
    {
        Ok(profile) => profile["proxyWallet"]
            .as_str()
            .filter(|wallet| is_valid_address(wallet))
            .map(str::to_string)
            .unwrap_or_else(|| address.to_string()),
        Err(_) => address.to_string(),
    }
}

fn events_are_soccer(events: &Value) -> bool {
    let events = match events.as_array() {
        Some(events) => events.clone(),
        None => vec![events.clone()],
    };
    events.iter().any(|event| {
        event["tags"].as_array().is_some_and(|tags| {
            tags.iter().any(|tag| {
                tag["slug"]
                    .as_str()
                    .is_some_and(|slug| slug.to_lowercase().contains("soccer"))
            })
        })
    })
}

async fn soccer_event_slugs(
    rows: &[Value],
    soccer_tokens: &std::collections::HashSet<String>,
) -> std::collections::HashSet<String> {
    let mut slugs: Vec<String> = Vec::new();
    for row in rows {
        if soccer_tokens.contains(row["token_id"].as_str().unwrap_or_default()) {
            continue;
        }
        let slug = row["event_slug"].as_str().unwrap_or_default();
        if !slug.is_empty() && !slugs.iter().any(|known| known == slug) {
            slugs.push(slug.to_string());
        }
    }
    let cfg = config();
    let mut soccer = std::collections::HashSet::new();
    for slug in slugs.iter().take(50) {
        if let Ok(events) = get_json(&cfg.polymarket_gamma_url, "/events", json!({ "slug": slug })).await
            && events_are_soccer(&events)
        {
            soccer.insert(slug.clone());
        }
    }
    soccer
}

fn row_is_soccer(
    row: &Value,
    soccer_tokens: &std::collections::HashSet<String>,
    soccer_slugs: &std::collections::HashSet<String>,
) -> bool {
    soccer_tokens.contains(row["token_id"].as_str().unwrap_or_default())
        || soccer_slugs.contains(row["event_slug"].as_str().unwrap_or_default())
}

async fn soccer_token_ids() -> std::collections::HashSet<String> {
    let cfg = config();
    match get_json(
        &cfg.polymarket_gamma_url,
        "/events",
        json!({ "tag_slug": "soccer", "active": true, "closed": false, "limit": 20 }),
    )
    .await
    {
        Ok(events) => parse_markets(&events)
            .iter()
            .flat_map(|m| m.outcomes.iter().map(|o| o.id.clone()))
            .collect(),
        Err(_) => Default::default(),
    }
}

impl Venue for Polymarket {
    fn id(&self) -> &'static str {
        "polymarket"
    }

    fn markets(&self) -> Fut<'_, Vec<Market>> {
        Box::pin(async move {
            let cfg = config();
            let events = get_json(
                &cfg.polymarket_gamma_url,
                "/events",
                json!({ "tag_slug": "soccer", "active": true, "closed": false, "limit": 20 }),
            )
            .await?;
            Ok(parse_markets(&events))
        })
    }

    fn order_book<'a>(&'a self, outcome_id: &'a str) -> Fut<'a, OrderBook> {
        Box::pin(async move {
            let cfg = config();
            let book = get_json(&cfg.polymarket_clob_url, "/book", json!({ "token_id": outcome_id })).await?;
            Ok(parse_book(&book, outcome_id))
        })
    }

    fn positions<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Position>> {
        Box::pin(async move {
            let address = ensure_valid_address(address)?;
            let cfg = config();
            let user = proxy_wallet(address).await;
            let soccer = soccer_token_ids().await;
            let page = get_json(
                &cfg.polymarket_data_url,
                "/v2/positions",
                json!({ "user": user, "limit": 100 }),
            )
            .await?;
            let rows = page["data"].as_array().cloned().unwrap_or_default();
            let soccer_slugs = soccer_event_slugs(&rows, &soccer).await;
            Ok(rows
                .iter()
                .map(|p| Position {
                    venue: "polymarket".into(),
                    market_id: p["condition_id"].as_str().unwrap_or_default().into(),
                    title: p["title"].as_str().unwrap_or_default().into(),
                    outcome: p["outcome"].as_str().unwrap_or_default().into(),
                    size: as_f64(&p["current_size"]).unwrap_or(0.0),
                    avg_price: as_f64(&p["avg_price"]),
                    current_price: as_f64(&p["current_price"]),
                    value: as_f64(&p["current_value"]),
                    pnl: as_f64(&p["total_pnl"]),
                    is_soccer: row_is_soccer(p, &soccer, &soccer_slugs),
                })
                .collect())
        })
    }

    fn trades<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Trade>> {
        Box::pin(async move {
            let address = ensure_valid_address(address)?;
            let cfg = config();
            let user = proxy_wallet(address).await;
            let soccer = soccer_token_ids().await;
            let mut rows = Vec::new();
            let mut cursor: Option<String> = None;
            loop {
                // Data API defaults to taker-only, dropping maker fills (live: 45 rows with false vs 41 default)...
                let mut query = json!({ "user": &user, "limit": 100, "taker_only": false });
                if let Some(cursor) = &cursor {
                    query["cursor"] = json!(cursor);
                }
                let page = get_json(&cfg.polymarket_data_url, "/v2/trades", query).await?;
                let data = page["data"].as_array().cloned().unwrap_or_default();
                if data.is_empty() {
                    break;
                }
                rows.extend(data);
                if rows.len() >= 500 {
                    rows.truncate(500);
                    break;
                }
                let pagination = &page["pagination"];
                if pagination["has_more"] != true {
                    break;
                }
                let Some(next) = pagination["next_cursor"].as_str().filter(|c| !c.is_empty()) else {
                    break;
                };
                if cursor.as_deref() == Some(next) {
                    break;
                }
                cursor = Some(next.to_string());
            }
            let soccer_slugs = soccer_event_slugs(&rows, &soccer).await;
            Ok(rows
                .iter()
                .map(|t| Trade {
                    venue: "polymarket".into(),
                    title: t["title"].as_str().unwrap_or_default().into(),
                    outcome: t["outcome"].as_str().unwrap_or_default().into(),
                    side: t["side"].as_str().unwrap_or_default().to_lowercase(),
                    price: as_f64(&t["price"]),
                    size: as_f64(&t["size"]).unwrap_or(0.0),
                    timestamp_ms: t["timestamp"].as_i64().unwrap_or(0) * 1000,
                    tx_hash: t["transaction_hash"].as_str().map(str::to_string),
                    is_soccer: row_is_soccer(t, &soccer, &soccer_slugs),
                })
                .collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gamma_soccer_market() {
        let events = json!([{
            "tags": [{"slug": "soccer", "label": "Soccer"}, {"slug": "epl", "label": "Premier League"}],
            "markets": [{
                "conditionId": "0xabc", "question": "Arsenal vs Chelsea?", "endDate": "2026-12-20T00:00:00Z",
                "volumeNum": 123.5, "liquidityNum": 42.0, "enableOrderBook": true,
                "outcomes": "[\"Arsenal\", \"Draw\", \"Chelsea\"]",
                "clobTokenIds": "[\"111\", \"222\", \"333\"]",
                "outcomePrices": "[\"0.5\", \"0.3\", \"0.2\"]"
            }]
        }]);
        let markets = parse_markets(&events);
        assert_eq!(markets.len(), 1);
        assert_eq!(markets[0].competition.as_deref(), Some("Premier League"));
        assert_eq!(markets[0].outcomes[1].label, "Draw");
        assert_eq!(markets[0].outcomes[1].price, Some(0.3));
    }

    #[test]
    fn event_tags_detect_soccer_slug() {
        let soccer = json!([{
            "slug": "ars-che-closed",
            "tags": [{"slug": "soccer", "label": "Soccer"}, {"slug": "epl", "label": "Premier League"}]
        }]);
        let other = json!([{
            "slug": "nba-finals",
            "tags": [{"slug": "basketball", "label": "Basketball"}]
        }]);
        assert!(events_are_soccer(&soccer));
        assert!(!events_are_soccer(&other));
        assert!(!events_are_soccer(&json!([])));
    }

    #[test]
    fn book_is_sorted_best_first_and_trimmed() {
        let book = json!({
            "bids": [{"price": "0.40", "size": "10"}, {"price": "0.45", "size": "5"}],
            "asks": [{"price": "0.60", "size": "1"}, {"price": "0.55", "size": "2"}]
        });
        let parsed = parse_book(&book, "111");
        assert_eq!(parsed.bids[0].price, 0.45);
        assert_eq!(parsed.asks[0].price, 0.55);
    }
}
