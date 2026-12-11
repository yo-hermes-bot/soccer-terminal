pub mod hip4;
pub mod polymarket;
pub mod types;

use std::future::Future;
use std::pin::Pin;

pub use types::{Level, Market, MarketOutcome, OrderBook, Position, Trade};

pub type Fut<'a, T> = Pin<Box<dyn Future<Output = Result<T, VenueError>> + Send + 'a>>;

#[derive(Debug, thiserror::Error)]
pub enum VenueError {
    #[error("unknown venue: {0}")]
    UnknownVenue(String),
    #[error("invalid address: {0}")]
    InvalidAddress(String),
    #[error("upstream: {0}")]
    Upstream(String),
}

impl From<laravel::http::client::Error> for VenueError {
    fn from(error: laravel::http::client::Error) -> Self {
        Self::Upstream(error.to_string())
    }
}

/// One venue = one module implementing this trait. See `docs/venues/README.md`.
pub trait Venue: Send + Sync {
    fn id(&self) -> &'static str;
    fn markets(&self) -> Fut<'_, Vec<Market>>;
    fn order_book<'a>(&'a self, outcome_id: &'a str) -> Fut<'a, OrderBook>;
    fn positions<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Position>>;
    fn trades<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Trade>>;
}

pub fn by_id(id: &str) -> Result<Box<dyn Venue>, VenueError> {
    match id {
        "polymarket" => Ok(Box::new(polymarket::Polymarket)),
        "hip4" => Ok(Box::new(hip4::Hip4)),
        other => Err(VenueError::UnknownVenue(other.into())),
    }
}

pub fn all() -> Vec<Box<dyn Venue>> {
    vec![Box::new(polymarket::Polymarket), Box::new(hip4::Hip4)]
}

pub fn is_valid_address(address: &str) -> bool {
    address.len() == 42
        && address.starts_with("0x")
        && address[2..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn ensure_valid_address(address: &str) -> Result<&str, VenueError> {
    if is_valid_address(address) {
        Ok(address)
    } else {
        Err(VenueError::InvalidAddress(address.into()))
    }
}

/// Venue numbers arrive as JSON numbers or strings depending on the API.
pub(crate) fn as_f64(value: &serde_json::Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_validated() {
        assert!(is_valid_address("0xD05A1A9E7a0Db557e45803E76449D02e9DAF51c1"));
        assert!(!is_valid_address("0x1234"));
        assert!(!is_valid_address("D05A1A9E7a0Db557e45803E76449D02e9DAF51c1"));
        assert!(!is_valid_address("0xZZ5A1A9E7a0Db557e45803E76449D02e9DAF51c1"));
    }
}
