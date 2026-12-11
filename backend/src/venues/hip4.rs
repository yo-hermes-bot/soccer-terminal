use std::collections::{HashMap, HashSet};

use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::{Fut, Venue, VenueError, as_f64, ensure_valid_address};
use crate::config::services::Terminal;
use crate::venues::types::{Level, Market, MarketOutcome, OrderBook, Position, Trade};

pub struct Hip4;

fn config() -> Terminal {
    laravel::config().section::<Terminal>().clone()
}

async fn info(request: Value) -> Result<Value, VenueError> {
    let cfg = config();
    let response = client::base_url(&cfg.hyperliquid_url)
        .post("/info")
        .json(request)
        .accept_json()
        .timeout(10.seconds())
        .ensure_successful()
        .await?;
    Ok(response.json()?)
}

/// HIP-4 encoding: `10 * outcome + side`, side 0 = first sideSpec (usually Yes).
pub(crate) fn coin_for(outcome: u64, side: u64) -> String {
    format!("#{}", 10 * outcome + side)
}

pub(crate) fn decode_coin(coin: &str) -> Option<(u64, u64)> {
    let encoding: u64 = coin.trim_start_matches(['#', '+']).parse().ok()?;
    if coin.starts_with('#') || coin.starts_with('+') {
        Some((encoding / 10, encoding % 10))
    } else {
        None
    }
}

fn is_soccer_sport(sport: &str) -> bool {
    let sport = sport.to_lowercase();
    sport.contains("soccer") || sport.contains("football")
}

/// Match titles are `A v B`; participant-less questions (e.g. tournament
/// winner) fall back to the competition name instead of `? v ?`.
fn pipe_title(fields: &HashMap<String, String>) -> String {
    match (fields.get("participantA"), fields.get("participantB")) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => format!("{a} v {b}"),
        _ => fields.get("competition").cloned().unwrap_or_else(|| "? v ?".into()),
    }
}

fn parse_pipe(description: &str) -> HashMap<String, String> {
    description
        .split('|')
        .filter_map(|pair| pair.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

/// `"20261213-1400"` (HL `scheduledStart`) → ISO string.
fn parse_hl_time(value: &str) -> Option<String> {
    let (date, time) = value.split_once('-')?;
    if date.len() != 8 || time.len() != 4 {
        return None;
    }
    Some(format!(
        "{}-{}-{}T{}:{}:00Z",
        &date[0..4],
        &date[4..6],
        &date[6..8],
        &time[0..2],
        &time[2..4]
    ))
}

struct NamedOutcome {
    id: u64,
    label: String,
}

struct SoccerIndex {
    markets: Vec<Market>,
    /// outcome id → (market title, side0 label, side1 label)
    labels: HashMap<u64, (String, String, String)>,
    soccer_outcomes: HashSet<u64>,
}

fn outcome_label(row: &Value) -> String {
    let description = row["description"].as_str().unwrap_or_default();
    if let Some(participant) = description.strip_prefix("participant:") {
        return participant.to_string();
    }
    if row["name"].as_str().unwrap_or_default().contains("Draw") {
        return "Draw".into();
    }
    row["sideSpecs"][0]["name"]
        .as_str()
        .unwrap_or("Yes")
        .trim_start_matches("template:")
        .to_string()
}

struct SettledOutcome {
    title: String,
    label0: String,
    label1: String,
    is_soccer: bool,
}

fn parse_settled_outcome(value: &Value, outcome_id: u64) -> Option<SettledOutcome> {
    if value.is_null() {
        return None;
    }
    let spec = &value["spec"];
    let question = &value["question"];
    if spec.is_null() && question.is_null() {
        return None;
    }
    let description = spec["description"].as_str().unwrap_or_default();
    let spec_name = spec["name"].as_str().unwrap_or_default();
    let question_name = question["name"].as_str().unwrap_or_default();
    let label0 = if let Some(participant) = description.strip_prefix("participant:") {
        participant.to_string()
    } else if description.is_empty()
        && (spec_name.to_lowercase().contains("draw") || question_name.to_lowercase().contains("sportscontestdraw"))
    {
        "Draw".into()
    } else {
        spec["sideSpecs"][0]["name"]
            .as_str()
            .unwrap_or("Yes")
            .trim_start_matches("template:")
            .to_string()
    };
    let label1 = spec["sideSpecs"][1]["name"]
        .as_str()
        .unwrap_or("No")
        .trim_start_matches("template:")
        .to_string();
    let fields = parse_pipe(question["description"].as_str().unwrap_or_default());
    let title = match pipe_title(&fields).as_str() {
        "? v ?" => format!("HIP-4 outcome #{outcome_id}"),
        title => title.to_string(),
    };
    let is_soccer = fields.get("sport").is_some_and(|s| is_soccer_sport(s));
    Some(SettledOutcome {
        title,
        label0,
        label1,
        is_soccer,
    })
}

async fn enrich_settled_outcomes(index: &mut SoccerIndex, fills: &[Value]) {
    let mut missing: Vec<u64> = Vec::new();
    for fill in fills {
        if fill["dir"].as_str() == Some("Settlement") {
            continue;
        }
        let coin = fill["coin"].as_str().unwrap_or_default();
        let Some((outcome, _side)) = decode_coin(coin) else {
            continue;
        };
        if !index.labels.contains_key(&outcome) && !missing.contains(&outcome) {
            missing.push(outcome);
        }
    }
    for outcome in missing.iter().take(50) {
        let Ok(settled) = info(json!({ "type": "settledOutcome", "outcome": outcome })).await else {
            continue;
        };
        let Some(parsed) = parse_settled_outcome(&settled, *outcome) else {
            continue;
        };
        index
            .labels
            .insert(*outcome, (parsed.title, parsed.label0, parsed.label1));
        if parsed.is_soccer {
            index.soccer_outcomes.insert(*outcome);
        }
    }
}

fn build_index(meta: &Value, prices: &HashMap<String, f64>) -> SoccerIndex {
    let outcomes: HashMap<u64, Value> = meta["outcomes"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|row| row["outcome"].as_u64().map(|id| (id, row.clone())))
        .collect();

    let mut markets = Vec::new();
    let mut labels = HashMap::new();
    let mut soccer_outcomes = HashSet::new();
    let mut grouped: HashSet<u64> = HashSet::new();

    for question in meta["questions"].as_array().cloned().unwrap_or_default() {
        let fields = parse_pipe(question["description"].as_str().unwrap_or_default());
        if !fields.get("sport").is_some_and(|s| is_soccer_sport(s)) {
            continue;
        }
        let title = pipe_title(&fields);
        let named: Vec<NamedOutcome> = question["namedOutcomes"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|id| id.as_u64())
            .map(|id| {
                grouped.insert(id);
                let label = outcomes
                    .get(&id)
                    .map(outcome_label)
                    .unwrap_or_else(|| format!("Outcome {id}"));
                soccer_outcomes.insert(id);
                labels.insert(id, (title.clone(), label.clone(), "No".into()));
                NamedOutcome { id, label }
            })
            .collect();
        if named.is_empty() {
            continue;
        }
        markets.push(Market {
            venue: "hip4".into(),
            id: question["question"].as_u64().unwrap_or_default().to_string(),
            title: title.clone(),
            competition: fields.get("competition").cloned(),
            ends_at: fields.get("scheduledStart").and_then(|v| parse_hl_time(v)),
            volume: None,
            liquidity: None,
            outcomes: named
                .iter()
                .map(|o| MarketOutcome {
                    id: coin_for(o.id, 0),
                    label: o.label.clone(),
                    price: prices.get(&coin_for(o.id, 0)).copied(),
                })
                .collect(),
        });
    }

    // Standalone soccer outcomes (e.g. future sportsContestWinner with sport:Soccer).
    for row in outcomes.values() {
        let Some(id) = row["outcome"].as_u64() else { continue };
        if grouped.contains(&id) {
            continue;
        }
        let fields = parse_pipe(row["description"].as_str().unwrap_or_default());
        if !fields.get("sport").is_some_and(|s| is_soccer_sport(s)) {
            continue;
        }
        let title = pipe_title(&fields);
        let side_label = |index: usize, fallback_key: &str| {
            row["sideSpecs"][index]["name"]
                .as_str()
                .unwrap_or_default()
                .trim_start_matches("template:")
                .replace(
                    "{shortNameA}",
                    fields.get("shortNameA").map(String::as_str).unwrap_or(""),
                )
                .replace(
                    "{shortNameB}",
                    fields.get("shortNameB").map(String::as_str).unwrap_or(""),
                )
                .replace(
                    "{participantA}",
                    fields.get("participantA").map(String::as_str).unwrap_or(""),
                )
                .replace(
                    "{participantB}",
                    fields.get("participantB").map(String::as_str).unwrap_or(""),
                )
                .if_empty_then(fallback_key, &fields)
        };
        let label0 = side_label(0, "participantA");
        let label1 = side_label(1, "participantB");
        soccer_outcomes.insert(id);
        labels.insert(id, (title.clone(), label0.clone(), label1.clone()));
        markets.push(Market {
            venue: "hip4".into(),
            id: id.to_string(),
            title: title.clone(),
            competition: fields.get("competition").cloned(),
            ends_at: fields.get("scheduledStart").and_then(|v| parse_hl_time(v)),
            volume: None,
            liquidity: None,
            outcomes: vec![
                MarketOutcome {
                    id: coin_for(id, 0),
                    label: label0,
                    price: prices.get(&coin_for(id, 0)).copied(),
                },
                MarketOutcome {
                    id: coin_for(id, 1),
                    label: label1,
                    price: prices.get(&coin_for(id, 1)).copied(),
                },
            ],
        });
    }

    SoccerIndex {
        markets,
        labels,
        soccer_outcomes,
    }
}

trait IfEmptyThen {
    fn if_empty_then(self, key: &str, fields: &HashMap<String, String>) -> String;
}
impl IfEmptyThen for String {
    fn if_empty_then(self, key: &str, fields: &HashMap<String, String>) -> String {
        if self.is_empty() {
            fields.get(key).cloned().unwrap_or_default()
        } else {
            self
        }
    }
}

async fn price_map() -> HashMap<String, f64> {
    match info(json!({ "type": "spotMetaAndAssetCtxs" })).await {
        Ok(meta) => meta[1]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|ctx| {
                let coin = ctx["coin"].as_str()?;
                let px = as_f64(&ctx["markPx"]).or_else(|| as_f64(&ctx["midPx"]))?;
                Some((coin.to_string(), px))
            })
            .collect(),
        Err(_) => HashMap::new(),
    }
}

async fn soccer_index() -> Result<SoccerIndex, VenueError> {
    let meta = info(json!({ "type": "outcomeMeta" })).await?;
    let prices = price_map().await;
    Ok(build_index(&meta, &prices))
}

fn parse_book(value: &Value, outcome_id: &str) -> OrderBook {
    let side = |index: usize| {
        let mut levels: Vec<Level> = value["levels"][index]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|level| {
                Some(Level {
                    price: as_f64(&level["px"])?,
                    size: as_f64(&level["sz"])?,
                })
            })
            .collect();
        levels.truncate(20);
        levels
    };
    OrderBook {
        venue: "hip4".into(),
        outcome_id: outcome_id.into(),
        bids: side(0),
        asks: side(1),
    }
}

impl Venue for Hip4 {
    fn id(&self) -> &'static str {
        "hip4"
    }

    fn markets(&self) -> Fut<'_, Vec<Market>> {
        Box::pin(async move { Ok(soccer_index().await?.markets) })
    }

    fn order_book<'a>(&'a self, outcome_id: &'a str) -> Fut<'a, OrderBook> {
        Box::pin(async move {
            let book = info(json!({ "type": "l2Book", "coin": outcome_id })).await?;
            if book.is_null() {
                return Err(VenueError::Upstream(format!("no book for {outcome_id}")));
            }
            Ok(parse_book(&book, outcome_id))
        })
    }

    fn positions<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Position>> {
        Box::pin(async move {
            let address = ensure_valid_address(address)?;
            let state = info(json!({ "type": "spotClearinghouseState", "user": address })).await?;
            let index = soccer_index().await?;
            let prices = price_map().await;
            let mut positions = Vec::new();
            for balance in state["balances"].as_array().cloned().unwrap_or_default() {
                let coin = balance["coin"].as_str().unwrap_or_default();
                let Some((outcome, side)) = decode_coin(coin) else {
                    continue;
                };
                let size = as_f64(&balance["total"]).unwrap_or(0.0);
                if size <= 0.0 {
                    continue;
                }
                let (title, label0, label1) = index
                    .labels
                    .get(&outcome)
                    .cloned()
                    .unwrap_or_else(|| (format!("HIP-4 outcome #{outcome}"), "Yes".into(), "No".into()));
                let current_price = prices.get(&coin_for(outcome, side)).copied();
                positions.push(Position {
                    venue: "hip4".into(),
                    market_id: outcome.to_string(),
                    title,
                    outcome: if side == 0 { label0 } else { label1 },
                    size,
                    avg_price: None,
                    current_price,
                    value: current_price.map(|px| px * size),
                    pnl: None,
                    is_soccer: index.soccer_outcomes.contains(&outcome),
                });
            }
            Ok(positions)
        })
    }

    fn trades<'a>(&'a self, address: &'a str) -> Fut<'a, Vec<Trade>> {
        Box::pin(async move {
            let address = ensure_valid_address(address)?;
            let fills = info(json!({ "type": "userFills", "user": address })).await?;
            let mut index = soccer_index().await?;
            let fills = fills.as_array().cloned().unwrap_or_default();
            enrich_settled_outcomes(&mut index, &fills).await;
            let mut trades = Vec::new();
            for fill in fills {
                if fill["dir"].as_str() == Some("Settlement") {
                    continue;
                }
                let coin = fill["coin"].as_str().unwrap_or_default();
                let Some((outcome, side)) = decode_coin(coin) else {
                    continue;
                };
                let (title, label0, label1) = index
                    .labels
                    .get(&outcome)
                    .cloned()
                    .unwrap_or_else(|| (format!("HIP-4 outcome #{outcome}"), "Yes".into(), "No".into()));
                trades.push(Trade {
                    venue: "hip4".into(),
                    title,
                    outcome: if side == 0 { label0 } else { label1 },
                    side: if fill["side"].as_str() == Some("B") {
                        "buy"
                    } else {
                        "sell"
                    }
                    .into(),
                    price: as_f64(&fill["px"]),
                    size: as_f64(&fill["sz"]).unwrap_or(0.0),
                    timestamp_ms: fill["time"].as_i64().unwrap_or(0),
                    tx_hash: fill["hash"].as_str().map(str::to_string),
                    is_soccer: index.soccer_outcomes.contains(&outcome),
                });
            }
            Ok(trades)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_encoding_round_trips() {
        assert_eq!(coin_for(66100, 0), "#661000");
        assert_eq!(decode_coin("#661000"), Some((66100, 0)));
        assert_eq!(decode_coin("+661001"), Some((66100, 1)));
        assert_eq!(decode_coin("USDC"), None);
    }

    #[test]
    fn parses_pipe_on_first_colon_only() {
        let fields = parse_pipe("perp:xyz:SPCX|participantA:Foo");
        assert_eq!(fields["perp"], "xyz:SPCX");
    }

    #[test]
    fn soccer_questions_become_markets_others_do_not() {
        let meta = json!({
            "outcomes": [
                {"outcome": 66100, "name": "template:sportsContestParticipant2", "description": "participant:Sunderland", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 66101, "name": "template:sportsContestDraw2", "description": "", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 66102, "name": "template:sportsContestParticipant2", "description": "participant:Nottingham Forest", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 999, "name": "template:sportsContestWinner", "description": "competition:NFL|participantA:A|participantB:B|sport:Tennis", "sideSpecs": [{"name": "A"}, {"name": "B"}]}
            ],
            "questions": [
                {"question": 822, "fallbackOutcome": 66099, "namedOutcomes": [66100, 66101, 66102],
                 "description": "competition:English Premier League|participantA:Sunderland|participantB:Nottingham Forest|scheduledStart:20261213-1400|sport:Soccer"}
            ]
        });
        let index = build_index(&meta, &HashMap::new());
        assert_eq!(index.markets.len(), 1);
        assert_eq!(index.markets[0].title, "Sunderland v Nottingham Forest");
        assert_eq!(index.markets[0].outcomes[1].label, "Draw");
        assert_eq!(index.markets[0].outcomes[0].id, "#661000");
        assert_eq!(index.markets[0].ends_at.as_deref(), Some("2026-12-13T14:00:00Z"));
        assert!(index.soccer_outcomes.contains(&66101));
        assert!(!index.soccer_outcomes.contains(&999));
    }

    #[test]
    fn sport_matcher_covers_soccer_variants() {
        assert!(is_soccer_sport("Soccer"));
        assert!(is_soccer_sport("football/soccer"));
        assert!(is_soccer_sport("Football"));
        assert!(is_soccer_sport("soccer"));
        assert!(!is_soccer_sport("Basketball"));
        assert!(!is_soccer_sport(""));
    }

    #[test]
    fn football_soccer_question_becomes_market() {
        let meta = json!({
            "outcomes": [
                {"outcome": 70000, "name": "template:sportsContestParticipant2", "description": "participant:Aston Villa", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
                {"outcome": 70001, "name": "template:sportsContestParticipant2", "description": "participant:Everton", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]}
            ],
            "questions": [
                {"question": 198, "fallbackOutcome": 69999, "namedOutcomes": [70000, 70001],
                 "description": "competition:English Premier League|participantA:Aston Villa|participantB:Everton|sport:football/soccer"}
            ]
        });
        let index = build_index(&meta, &HashMap::new());
        assert_eq!(index.markets.len(), 1);
        assert_eq!(index.markets[0].title, "Aston Villa v Everton");
        assert!(index.soccer_outcomes.contains(&70000));
    }

    #[test]
    fn tournament_winner_question_title_falls_back_to_competition() {
        let meta = json!({
            "outcomes": [
                {"outcome": 1474, "name": "template:sportsTournamentParticipant", "description": "participant:Manchester City", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]}
            ],
            "questions": [
                {"question": 198, "fallbackOutcome": 1472, "namedOutcomes": [1474],
                 "description": "competition:English Premier League|sport:football/soccer"}
            ]
        });
        let index = build_index(&meta, &HashMap::new());
        assert_eq!(index.markets.len(), 1);
        assert_eq!(index.markets[0].title, "English Premier League");
        assert_eq!(index.labels[&1474].0, "English Premier League");
        assert_eq!(index.labels[&1474].1, "Manchester City");
        assert!(index.soccer_outcomes.contains(&1474));
    }

    #[test]
    fn settled_participant_outcome_derives_label_title_and_soccer() {
        let settled = json!({
            "spec": {"description": "participant:Everton", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
            "question": {
                "name": "template:sportsContestResult",
                "description": "competition:English Premier League|participantA:Aston Villa|participantB:Everton|sport:Soccer"
            }
        });
        let parsed = parse_settled_outcome(&settled, 51862).unwrap();
        assert_eq!(parsed.label0, "Everton");
        assert_eq!(parsed.label1, "No");
        assert_eq!(parsed.title, "Aston Villa v Everton");
        assert!(parsed.is_soccer);
    }

    #[test]
    fn settled_draw_outcome_labels_draw() {
        let settled = json!({
            "spec": {"name": "template:sportsContestDraw", "description": "", "sideSpecs": [{"name": "Yes"}, {"name": "No"}]},
            "question": {
                "name": "template:sportsContestResult",
                "description": "competition:English Premier League|participantA:Aston Villa|participantB:Everton|sport:Soccer"
            }
        });
        let parsed = parse_settled_outcome(&settled, 51863).unwrap();
        assert_eq!(parsed.label0, "Draw");
        assert_eq!(parsed.title, "Aston Villa v Everton");
        assert!(parsed.is_soccer);
    }

    #[test]
    fn settled_outcome_falls_back_to_side_spec_name_and_bare_title() {
        let settled = json!({
            "spec": {"description": "", "sideSpecs": [{"name": "Custom"}, {"name": "Other"}]},
            "question": {"name": "template:sportsContestResult", "description": "sport:Soccer"}
        });
        let parsed = parse_settled_outcome(&settled, 51864).unwrap();
        assert_eq!(parsed.label0, "Custom");
        assert_eq!(parsed.label1, "Other");
        assert_eq!(parsed.title, "HIP-4 outcome #51864");
        assert!(parsed.is_soccer);
    }

    #[test]
    fn settled_outcome_null_is_none() {
        assert!(parse_settled_outcome(&json!(null), 51862).is_none());
    }
}
