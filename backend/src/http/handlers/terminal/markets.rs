use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{TerminalQuery, collect_markets, resolve_address};
use crate::config::services::Terminal;

pub async fn index(Query(query): Query<TerminalQuery>) -> Page {
    let cfg = laravel::config().section::<Terminal>().clone();
    let address = resolve_address(&query, &cfg);
    let (markets, venue_errors) = collect_markets().await;

    inertia::render(
        "Terminal/Markets",
        props! { markets, venueErrors => venue_errors, address },
    )
}
