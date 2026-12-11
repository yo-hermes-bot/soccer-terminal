use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Market {
    pub venue: String,
    pub id: String,
    pub title: String,
    pub competition: Option<String>,
    pub ends_at: Option<String>,
    pub volume: Option<f64>,
    pub liquidity: Option<f64>,
    pub outcomes: Vec<MarketOutcome>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketOutcome {
    /// Venue-native order-book key: Polymarket `token_id`, HIP-4 `#<encoding>` coin.
    pub id: String,
    pub label: String,
    pub price: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Level {
    pub price: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderBook {
    pub venue: String,
    pub outcome_id: String,
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub venue: String,
    pub market_id: String,
    pub title: String,
    pub outcome: String,
    pub size: f64,
    pub avg_price: Option<f64>,
    pub current_price: Option<f64>,
    pub value: Option<f64>,
    pub pnl: Option<f64>,
    pub is_soccer: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trade {
    pub venue: String,
    pub title: String,
    pub outcome: String,
    pub side: String,
    pub price: Option<f64>,
    pub size: f64,
    pub timestamp_ms: i64,
    pub tx_hash: Option<String>,
    pub is_soccer: bool,
}
