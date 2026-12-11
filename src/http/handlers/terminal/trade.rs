use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{TerminalQuery, collect_markets, resolve_address};
use crate::config::services::Terminal;
use crate::venues;

pub async fn show(Query(query): Query<TerminalQuery>) -> Page {
    let cfg = laravel::config().section::<Terminal>().clone();
    let address = resolve_address(&query, &cfg);
    let (markets, mut venue_errors) = collect_markets().await;

    let market = markets
        .iter()
        .find(|m| {
            query.venue.as_deref() == Some(m.venue.as_str())
                && query.market.as_deref() == Some(m.id.as_str())
        })
        .or_else(|| {
            markets
                .iter()
                .find(|m| query.market.as_deref() == Some(m.id.as_str()))
        })
        .or_else(|| markets.first());

    let (selected_venue, selected_market_id, selected_outcome_id, initial_book) =
        match market {
            Some(market) => {
                let outcome = market
                    .outcomes
                    .iter()
                    .find(|o| query.outcome.as_deref() == Some(o.id.as_str()))
                    .or_else(|| market.outcomes.first());
                let initial_book = match outcome {
                    Some(outcome) => match venues::by_id(&market.venue) {
                        Ok(venue) => match venue.order_book(&outcome.id).await {
                            Ok(book) => Some(book),
                            Err(error) => {
                                venue_errors.push(format!("{}: {error}", market.venue));
                                None
                            }
                        },
                        Err(error) => {
                            venue_errors.push(error.to_string());
                            None
                        }
                    },
                    None => None,
                };
                (
                    market.venue.clone(),
                    market.id.clone(),
                    outcome.map(|o| o.id.clone()),
                    initial_book,
                )
            }
            None => (String::new(), String::new(), None, None),
        };

    inertia::render(
        "Terminal/Trade",
        props! {
            markets,
            venueErrors => venue_errors,
            address,
            selectedVenue => selected_venue,
            selectedMarketId => selected_market_id,
            selectedOutcomeId => selected_outcome_id,
            initialBook => initial_book,
        },
    )
}
