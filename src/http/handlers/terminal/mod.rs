pub mod markets;
pub mod order_book;
pub mod positions;
pub mod trade;
pub mod trades;

use crate::config::services::Terminal;
use crate::venues::{self, Market, Position, Trade};

#[derive(Debug)]
#[laravel::query]
pub struct TerminalQuery {
    pub address: Option<String>,
    pub venue: Option<String>,
    pub market: Option<String>,
    pub outcome: Option<String>,
}

pub fn resolve_address(query: &TerminalQuery, terminal: &Terminal) -> String {
    match query
        .address
        .as_deref()
        .filter(|a| venues::is_valid_address(a))
    {
        Some(address) => address.to_string(),
        None => terminal.default_wallet.clone(),
    }
}

pub async fn collect_markets() -> (Vec<Market>, Vec<String>) {
    let mut markets = Vec::new();
    let mut errors = Vec::new();
    for venue in venues::all() {
        match venue.markets().await {
            Ok(found) => markets.extend(found),
            Err(error) => errors.push(format!("{}: {error}", venue.id())),
        }
    }
    (markets, errors)
}

pub async fn collect_positions(address: &str) -> (Vec<Position>, Vec<String>) {
    let mut positions = Vec::new();
    let mut errors = Vec::new();
    for venue in venues::all() {
        match venue.positions(address).await {
            Ok(found) => positions.extend(found),
            Err(error) => errors.push(format!("{}: {error}", venue.id())),
        }
    }
    positions.sort_by(|a, b| {
        b.value
            .unwrap_or(0.0)
            .partial_cmp(&a.value.unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    (positions, errors)
}

pub async fn collect_trades(address: &str) -> (Vec<Trade>, Vec<String>) {
    let mut trades = Vec::new();
    let mut errors = Vec::new();
    for venue in venues::all() {
        match venue.trades(address).await {
            Ok(found) => trades.extend(found),
            Err(error) => errors.push(format!("{}: {error}", venue.id())),
        }
    }
    trades.sort_by(|a, b| b.timestamp_ms.cmp(&a.timestamp_ms));
    (trades, errors)
}
