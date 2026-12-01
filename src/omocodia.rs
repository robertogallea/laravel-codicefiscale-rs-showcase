//! The Omocodia playground at `/explore/omocodia`.
//!
//! Everything lives in the query string, so every state is a linkable GET:
//! `code` is the loaded codice fiscale and `switches` is seven `0`/`1`
//! characters, one per omocodia-sensitive position in the order of
//! [`codicefiscale::OMOCODIA_POSITIONS`]. Without `switches` the page starts
//! from the loaded code's own substitutions.

use codicefiscale::{CodiceFiscale, OMOCODIA_POSITIONS, OmocodiaPositions};
use laravel::http::{Query, Request};
use laravel::view::{View, data, view};
use serde::Serialize;

use crate::features;

/// The code the page arrives with.
const SAMPLE_CODE: &str = "RSSMRA95E05F205Z";

/// The translation key of each switch's label, in position order.
const POSITION_KEYS: [&str; 7] = [
    "year_1",
    "year_2",
    "day_1",
    "day_2",
    "birthplace_1",
    "birthplace_2",
    "birthplace_3",
];

/// The page's query string.
#[laravel::query]
pub struct Params {
    code: Option<String>,
    switches: Option<String>,
}

/// One switch: a link that flips its position.
#[derive(Serialize)]
struct Switch {
    key: &'static str,
    label_key: String,
    on: bool,
    href: String,
}

/// What a loaded code shows.
#[derive(Serialize)]
struct Loaded {
    canonical: String,
    level: u32,
    variant: String,
    equivalent: bool,
    switches: Vec<Switch>,
}

/// `GET /explore/omocodia`.
pub async fn show(Query(params): Query<Params>, request: Request) -> View {
    // The query extractor reads a blank `code=` as absent; a submitted blank
    // form is a malformed code (as in PHP), only a missing parameter loads the sample.
    let submitted = request.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|pair| pair.split('=').next() == Some("code"))
    });
    let code = match params.code.as_deref().map(str::trim) {
        Some(code) if !code.is_empty() => code,
        _ if submitted => "",
        _ => SAMPLE_CODE,
    }
    .to_owned();
    // Format only, as in PHP: the check character is not validated.
    let loaded = code
        .parse::<CodiceFiscale>()
        .ok()
        .map(|parsed| load(&parsed, params.switches.as_deref()));

    view(
        "explore.omocodia",
        data! {
            frame => features::frame("omocodia"),
            code => code,
            loaded => loaded,
        },
    )
}

fn load(code: &CodiceFiscale, switches: Option<&str>) -> Loaded {
    let canonical = code.canonical();
    let chosen = switches
        .and_then(parse_switches)
        .unwrap_or_else(|| code.omocodia_positions());
    let variant = canonical.omocodia_variant(chosen);

    let switches = POSITION_KEYS
        .iter()
        .zip(OMOCODIA_POSITIONS)
        .map(|(key, position)| {
            let on = chosen.contains(position);
            Switch {
                key,
                label_key: format!("messages.omocodia.positions.{key}"),
                on,
                href: format!(
                    "/explore/omocodia?code={}&switches={}",
                    code.as_str(),
                    format_switches(flip(chosen, position))
                ),
            }
        })
        .collect();

    Loaded {
        canonical: canonical.as_str().to_owned(),
        level: code.omocodia_level(),
        equivalent: variant.is_equivalent_to(&canonical),
        variant: variant.as_str().to_owned(),
        switches,
    }
}

/// `positions` with `position` added or removed.
fn flip(positions: OmocodiaPositions, position: usize) -> OmocodiaPositions {
    let bit = OMOCODIA_POSITIONS
        .iter()
        .position(|p| *p == position)
        .expect("an omocodia position");
    OmocodiaPositions::from_bits(positions.bits() ^ (1 << bit)).expect("seven bits")
}

fn format_switches(positions: OmocodiaPositions) -> String {
    OMOCODIA_POSITIONS
        .iter()
        .map(|position| {
            if positions.contains(*position) {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

/// Seven `0`/`1` characters; anything else is not a switch string.
fn parse_switches(switches: &str) -> Option<OmocodiaPositions> {
    if switches.len() != OMOCODIA_POSITIONS.len() {
        return None;
    }
    let mut positions = Vec::new();
    for (position, flag) in OMOCODIA_POSITIONS.iter().zip(switches.chars()) {
        match flag {
            '1' => positions.push(*position),
            '0' => {}
            _ => return None,
        }
    }
    OmocodiaPositions::from_positions(&positions)
}
