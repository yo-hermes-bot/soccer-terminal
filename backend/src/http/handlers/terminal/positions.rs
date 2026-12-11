use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{TerminalQuery, collect_positions, resolve_address};
use crate::config::services::Terminal;

pub async fn index(Query(query): Query<TerminalQuery>) -> Page {
    let cfg = laravel::config().section::<Terminal>().clone();
    let address = resolve_address(&query, &cfg);
    let (positions, venue_errors) = collect_positions(&address).await;

    inertia::render(
        "Terminal/Positions",
        props! { positions, venueErrors => venue_errors, address },
    )
}
