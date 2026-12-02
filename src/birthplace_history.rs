//! The Birthplace history page at `/explore/birthplace-history`.
//!
//! Two codes are resolved on one birth date against the Real repository:
//! `G698`, a comune with two genuine identity changes (Piperno renamed
//! Priverno in 1928, reprovinced RM to LT in 1934), and `X999`, a code the
//! dataset has never had. The date lives in the query string; an
//! `HX-Request` gets only the results block.

use codicefiscale::{BirthPlaceCode, BirthPlaceRepository};
use laravel::container::Inject;
use laravel::http::{Query, Request};
use laravel::time::civil::Date;
use laravel::view::{View, data, view};
use laravel_codicefiscale::BirthPlaces;
use serde::Serialize;

use crate::features;

/// The date the page arrives with.
const DEFAULT_DATE: &str = "1990-01-01";

/// The renamed, reprovinced comune.
const RENAMED_COMUNE_CODE: &str = "G698";

/// A code verified absent from the dataset.
const NEVER_EXISTED_CODE: &str = "X999";

/// The page's query string.
#[laravel::query]
pub struct Params {
    date: Option<String>,
}

/// What one code shows on the date.
#[derive(Serialize)]
struct Resolution {
    code: &'static str,
    /// `valid`, `not_valid_on_date`, `never_existed` or `no_date`.
    status: &'static str,
    name: Option<String>,
    province: Option<String>,
}

/// `GET /explore/birthplace-history`.
pub async fn show(
    Query(params): Query<Params>,
    places: Inject<BirthPlaces>,
    request: Request,
) -> View {
    // The query extractor reads a blank `date=` as absent; a submitted blank
    // field means "no date", only a missing parameter loads the default.
    let submitted = request.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|pair| pair.split('=').next() == Some("date"))
    });
    let text = match params.date.as_deref().map(str::trim) {
        Some(date) if !date.is_empty() => date,
        _ if submitted => "",
        _ => DEFAULT_DATE,
    }
    .to_owned();
    let date: Option<Date> = text.parse().ok();

    let repository = places.current();
    let resolutions: Vec<Resolution> = [RENAMED_COMUNE_CODE, NEVER_EXISTED_CODE]
        .into_iter()
        .map(|code| resolve(&*repository, code, date))
        .collect();

    let page = view(
        "explore.birthplace_history",
        data! {
            frame => features::frame("birthplace_history"),
            date => text,
            history => &resolutions[0],
            never_existed => &resolutions[1],
        },
    );
    if request.header("hx-request").is_some() {
        page.fragment("results")
    } else {
        page
    }
}

/// What `code` shows on `date`; `None` is a blank or unparseable date.
fn resolve(
    repository: &dyn BirthPlaceRepository,
    code: &'static str,
    date: Option<Date>,
) -> Resolution {
    let without_place = |status| Resolution {
        code,
        status,
        name: None,
        province: None,
    };
    let Some(date) = date else {
        return without_place("no_date");
    };
    let code_value: BirthPlaceCode = code.parse().expect("a well-formed code");
    if repository.eras(&code_value).is_empty() {
        return without_place("never_existed");
    }
    match repository.find(&code_value, date) {
        None => without_place("not_valid_on_date"),
        Some(place) => Resolution {
            name: Some(place.name().to_owned()),
            province: place.province().map(str::to_owned),
            ..without_place("valid")
        },
    }
}
