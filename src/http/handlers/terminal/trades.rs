use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{TerminalQuery, collect_trades, resolve_address};
use crate::config::services::Terminal;

pub async fn index(Query(query): Query<TerminalQuery>) -> Page {
    let cfg = laravel::config().section::<Terminal>().clone();
    let address = resolve_address(&query, &cfg);
    let (trades, venue_errors) = collect_trades(&address).await;

    inertia::render(
        "Terminal/Trades",
        props! { trades, venueErrors => venue_errors, address },
    )
}
