use laravel::prelude::*;

use super::TerminalQuery;
use crate::venues::{self, OrderBook, VenueError};

pub async fn show(Query(query): Query<TerminalQuery>) -> laravel::Result<Json<OrderBook>> {
    let venue_id = query.venue.as_deref().unwrap_or_default();
    let outcome_id = query.outcome.as_deref().unwrap_or_default();
    if venue_id.is_empty() || outcome_id.is_empty() {
        return Err(laravel::abort(400));
    }
    let venue = match venues::by_id(venue_id) {
        Ok(venue) => venue,
        Err(VenueError::UnknownVenue(_)) => return Err(laravel::abort(404)),
        Err(_) => return Err(laravel::abort(502)),
    };
    match venue.order_book(outcome_id).await {
        Ok(book) => Ok(Json(book)),
        Err(_) => Err(laravel::abort(502)),
    }
}
