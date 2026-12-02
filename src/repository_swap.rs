//! The Repository swap Explore page at `/explore/repositories`.
//!
//! One fixed code is resolved through two implementations of
//! `BirthPlaceRepository`: the Real repository (the adapter's `BirthPlaces`,
//! which the hero tool always uses) and the Demo repository defined here. The
//! choice is the `?repository=` query, so each state is a linkable GET. The
//! Demo repository is never registered with the application.

use std::sync::Arc;

use codicefiscale::{
    BirthPlace, BirthPlaceCode, BirthPlaceRepository, Gender, Generator, Person,
    normalize_place_name,
};
use laravel::container::Inject;
use laravel::http::{Query, Request};
use laravel::time::civil::Date;
use laravel::view::{View, data, view};
use laravel_codicefiscale::BirthPlaces;

use crate::hero::DecodeState;
use crate::{features, locale};

/// The Demo repository: three fictional foreign places, each valid from
/// 0001-01-01 with no end. Their `X` codes never occur in real data, so they
/// cannot collide with it.
#[derive(Debug, Clone)]
pub struct DemoBirthPlaceRepository {
    places: Vec<BirthPlace>,
}

impl DemoBirthPlaceRepository {
    /// The three places: Atlantis, Narnia and Wakanda.
    pub fn new() -> Self {
        let epoch: Date = "0001-01-01".parse().expect("a valid date");
        let place = |code: &str, name: &str, country: &str| BirthPlace::Foreign {
            code: code.parse().expect("a birthplace code"),
            name: name.to_owned(),
            country: country.parse().expect("a country code"),
            valid_from: epoch,
            valid_to: None,
        };
        Self {
            places: vec![
                place("X001", "Atlantis", "ATL"),
                place("X002", "Narnia", "NAR"),
                place("X003", "Wakanda", "WKD"),
            ],
        }
    }
}

impl Default for DemoBirthPlaceRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl BirthPlaceRepository for DemoBirthPlaceRepository {
    fn eras(&self, code: &BirthPlaceCode) -> Vec<BirthPlace> {
        let mut eras: Vec<_> = self
            .places
            .iter()
            .filter(|place| place.code() == code)
            .cloned()
            .collect();
        eras.sort_by_key(BirthPlace::valid_from);
        eras
    }

    fn find(&self, code: &BirthPlaceCode, on: Date) -> Option<BirthPlace> {
        self.places
            .iter()
            .find(|place| place.code() == code && place.was_valid_on(on))
            .cloned()
    }

    fn search(&self, name: &str, on: Option<Date>, limit: Option<usize>) -> Vec<BirthPlace> {
        let needle = normalize_place_name(name);
        self.places
            .iter()
            .filter(|place| on.is_none_or(|date| place.was_valid_on(date)))
            .filter(|place| normalize_place_name(place.name()).contains(&needle))
            .take(limit.unwrap_or(usize::MAX))
            .cloned()
            .collect()
    }
}

/// The birthplace of the demonstration code: it exists only in the Demo
/// repository, which is what makes the swap visible.
const DEMONSTRATION_BIRTH_PLACE: &str = "X001";

/// The code every repository resolves: Mario Rossi, 1995-05-05, male, born in
/// Atlantis. Generated per request, as in PHP.
fn demonstration_code() -> String {
    let birth_date: Date = "1995-05-05".parse().expect("a valid date");
    let birth_place: BirthPlaceCode = DEMONSTRATION_BIRTH_PLACE
        .parse()
        .expect("a birthplace code");
    let person = Person::new("Mario", "Rossi", birth_date, birth_place, Gender::Male);

    Generator::new()
        .generate(&person)
        .expect("the demonstration person is encodable")
        .as_str()
        .to_owned()
}

/// The page's query string.
#[laravel::query]
pub struct Params {
    repository: Option<String>,
}

/// `GET /explore/repositories`: the demonstration code resolved through the
/// chosen repository, Demo unless `repository=real`.
pub async fn show(
    Query(params): Query<Params>,
    places: Inject<BirthPlaces>,
    request: Request,
) -> View {
    let real = params.repository.as_deref() == Some("real");
    let repository: Arc<dyn BirthPlaceRepository> = if real {
        places.current()
    } else {
        Arc::new(DemoBirthPlaceRepository::new())
    };
    let code = demonstration_code();
    let resolved = DecodeState::against(&code, repository, locale::of(&request));

    view(
        "explore.repository_swap",
        data! {
            frame => features::frame("repository_swap"),
            repository => if real { "real" } else { "demo" },
            code => code,
            resolved => resolved,
        },
    )
}
