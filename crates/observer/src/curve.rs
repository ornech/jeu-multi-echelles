//! Evolution of price and stock of each market line, taken from the FactLog alone (OBS-I7), and
//! its drawing, computed in integers only (OBS-I8).

use std::collections::BTreeMap;

use kernel::{Fact, FactPayload, Market, RegionState, TickDuration};

use crate::WEEK_MS;

const LINE_DECLARED: &str = "market.line.declared";
const FLOWS_APPLIED: &str = "market.flows.applied";
const PRICE_ASSESSED: &str = "market.price.assessed";

/// Size of a drawing; the plot runs from `LEFT` to `RIGHT` and from `TOP` down to `ZERO`.
const WIDTH: u32 = 600;
const HEIGHT: u32 = 200;
const LEFT: u32 = 10;
const RIGHT: u32 = 590;
const TOP: u32 = 30;
const ZERO: u32 = 170;
const MAX_LABEL_Y: u32 = 15;
const WEEK_LABEL_Y: u32 = 190;

/// A line after the last fact of a tick that wrote its stock or its price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Point {
    pub(crate) tick: u64,
    pub(crate) price: i64,
    pub(crate) stock: i64,
}

/// Whole weeks of world time elapsed at `tick`.
pub(crate) fn week(tick: u64) -> u128 {
    u128::from(tick) * u128::from(TickDuration::REGION_DEFAULT_MS) / u128::from(WEEK_MS)
}

/// The points of every market line, by station then good.
pub(crate) fn curves(facts: &[&Fact]) -> BTreeMap<(i64, i64), Vec<Point>> {
    let mut market = Market::default();
    let mut curves: BTreeMap<(i64, i64), Vec<Point>> = BTreeMap::new();
    // A price fact names no line: it answers the flows fact that does.
    let mut flows: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for &fact in facts {
        market
            .apply(fact)
            .expect("the market accepts every recorded fact");
        let named = match fact.payload() {
            FactPayload::Declared(declared) => declared
                .fields
                .get("station")
                .copied()
                .zip(declared.fields.get("good").copied()),
            _ => None,
        };
        let written = match fact.fact_type() {
            LINE_DECLARED => named,
            FLOWS_APPLIED => {
                flows.extend(named.map(|key| (fact.id(), key)));
                named
            }
            PRICE_ASSESSED => fact.causation().and_then(|cause| flows.get(cause).copied()),
            _ => None,
        };
        let Some((station, good)) = written else {
            continue;
        };
        let line = market.line(station, good).expect("a declared line");
        let point = Point {
            tick: fact.tick(),
            price: line.price,
            stock: line.stock,
        };
        let points = curves.entry((station, good)).or_default();
        match points.last_mut() {
            Some(last) if last.tick == point.tick => *last = point,
            _ => points.push(point),
        }
    }
    curves
}

/// A drawing of `(tick, value)` points, in tick order: time across, values upwards from zero.
/// The three labels are HTML already escaped.
pub(crate) fn drawing(
    values: &[(u64, i64)],
    max_label: &str,
    first_week: &str,
    last_week: &str,
) -> String {
    let first = values.first().map_or(0, |(tick, _)| *tick);
    let span = values.last().map_or(0, |(tick, _)| *tick - first);
    let highest = largest(values);
    let coordinates: Vec<(u128, u128)> = values
        .iter()
        .map(|(tick, value)| {
            let across = scaled(u128::from(tick - first), RIGHT - LEFT, u128::from(span));
            let up = scaled(
                u128::from(value.unsigned_abs()),
                ZERO - TOP,
                u128::from(highest.unsigned_abs()),
            );
            (u128::from(LEFT) + across, u128::from(ZERO) - up)
        })
        .collect();
    let shape = match coordinates.as_slice() {
        [(x, y)] => format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"3\"/>"),
        _ => {
            let points: Vec<String> = coordinates
                .iter()
                .map(|(x, y)| format!("{x},{y}"))
                .collect();
            format!("<polyline points=\"{}\"/>", points.join(" "))
        }
    };
    format!(
        "<svg viewBox=\"0 0 {WIDTH} {HEIGHT}\" width=\"{WIDTH}\" height=\"{HEIGHT}\">\n\
         <line x1=\"{LEFT}\" y1=\"{ZERO}\" x2=\"{RIGHT}\" y2=\"{ZERO}\"/>\n\
         {shape}\n\
         <text x=\"{LEFT}\" y=\"{MAX_LABEL_Y}\">{max_label}</text>\n\
         <text x=\"{LEFT}\" y=\"{WEEK_LABEL_Y}\">{first_week}</text>\n\
         <text x=\"{RIGHT}\" y=\"{WEEK_LABEL_Y}\" text-anchor=\"end\">{last_week}</text>\n\
         </svg>\n"
    )
}

/// The largest value of a drawing; quantities and prices are never negative.
pub(crate) fn largest(values: &[(u64, i64)]) -> i64 {
    values.iter().map(|(_, value)| *value).max().unwrap_or(0)
}

/// `part` of `whole` brought to `length`; zero when there is nothing to share.
fn scaled(part: u128, length: u32, whole: u128) -> u128 {
    (part * u128::from(length)).checked_div(whole).unwrap_or(0)
}
