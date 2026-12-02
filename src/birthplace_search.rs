//! The birthplace search box's options: a `BirthPlaceRepository::search` call
//! turned into combobox-ready options, ranked and deduplicated by
//! BirthPlaceCode. Every page with a birthplace search box uses it. It ports
//! the PHP showcase's `BirthPlaceOptionSearcher`.
//!
//! Options are ranked by match quality rather than by the repository's
//! most-recent-era order: an exact name first, then a name starting with the
//! query, then any other substring match. A code-shaped query also looks that
//! BirthPlaceCode up, and counts as an exact match. Dedupe keeps the first
//! occurrence of a code, so a place with several eras becomes one option, under
//! its latest name. Within each tier the options end up alphabetical.

use std::collections::HashSet;

use codicefiscale::{BirthPlace, BirthPlaceCode, BirthPlaceRepository, normalize_place_name};
use serde::Serialize;

/// How many options a search offers.
const LIMIT: usize = 10;

/// How many raw name matches are fetched before ranking: headroom for exact
/// and prefix matches to surface even when they are not the most recent era.
const POOL: usize = LIMIT * 5;

/// One option of the search box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BirthPlaceOption {
    /// The BirthPlaceCode the option stands for.
    pub code: String,
    /// What the visitor reads: `NAME (CODE)`.
    pub label: String,
}

/// The options for `query` over `repository`; none for a blank query.
pub fn search(repository: &dyn BirthPlaceRepository, query: &str) -> Vec<BirthPlaceOption> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let normalized_query = normalize_place_name(query);

    let mut ranked: Vec<(u8, BirthPlace)> = Vec::new();
    if let Some(place) = latest_era(repository, query) {
        ranked.push((0, place));
    }
    for place in repository.search(query, None, Some(POOL)) {
        ranked.push((tier(&place, &normalized_query), place));
    }
    // Stable, so the repository's recency order decides which era wins a code.
    ranked.sort_by_key(|(tier, _)| *tier);

    let mut seen = HashSet::new();
    let mut selected: Vec<(u8, String, BirthPlace)> = ranked
        .into_iter()
        .filter(|(_, place)| seen.insert(place.code().clone()))
        .take(LIMIT)
        .map(|(tier, place)| (tier, normalize_place_name(place.name()), place))
        .collect();
    selected.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));

    selected
        .into_iter()
        .map(|(_, _, place)| BirthPlaceOption {
            code: place.code().to_string(),
            label: label(&place),
        })
        .collect()
}

/// The label of the place a BirthPlaceCode stands for today, as the search box
/// shows it; `None` for a code the repository does not know.
pub fn label_of(repository: &dyn BirthPlaceRepository, code: &str) -> Option<String> {
    latest_era(repository, code).map(|place| label(&place))
}

fn latest_era(repository: &dyn BirthPlaceRepository, text: &str) -> Option<BirthPlace> {
    let code: BirthPlaceCode = text.parse().ok()?;
    repository.eras(&code).pop()
}

fn tier(place: &BirthPlace, normalized_query: &str) -> u8 {
    let name = normalize_place_name(place.name());
    if name == normalized_query {
        0
    } else if name.starts_with(normalized_query) {
        1
    } else {
        2
    }
}

fn label(place: &BirthPlace) -> String {
    format!("{} ({})", place.name(), place.code())
}
