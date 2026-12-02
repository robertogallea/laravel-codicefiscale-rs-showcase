//! The Birth-year resolution playground at `/explore/birth-date-resolver`.
//!
//! Everything lives in the query string, so every state is a linkable GET; the
//! debounced HTMX form asks for the `result` fragment of the same URL. A field
//! missing from the query takes its default, a field present but blank is blank
//! (and gives "No plausible date"), as the PHP twin's cleared inputs do.
//!
//! The page builds a [`BirthDateResolutionContext`] by hand over the calendar-valid
//! candidates and runs the [`DefaultBirthDateResolver`] with the chosen maximum
//! age, today as the reference date and the Real repository.

use codicefiscale::{
    BirthDateResolutionContext, BirthDateResolver, BirthPlaceCode, DefaultBirthDateResolver,
};
use laravel::container::Inject;
use laravel::http::{Query, Request};
use laravel::time::civil::Date;
use laravel::view::{View, data, view};
use laravel_codicefiscale::BirthPlaces;
use serde::Serialize;

use crate::{birthplace_search, features};

/// The page's query string. Blank values read as absent here, so presence is
/// checked on the raw query string (see [`submitted`]).
#[laravel::query]
pub struct Params {
    month: Option<String>,
    day: Option<String>,
    year: Option<String>,
    max_age: Option<String>,
    birth_place_code: Option<String>,
}

/// What the form arrives with: 20 May, year 26, a maximum age of 120, Milan.
const DEFAULT_MONTH: &str = "5";
const DEFAULT_DAY: &str = "20";
const DEFAULT_YEAR: &str = "26";
const DEFAULT_MAX_AGE: &str = "120";
const DEFAULT_BIRTH_PLACE: &str = "F205";

/// What the form shows and what it resolved to.
#[derive(Serialize)]
struct Playground {
    month: String,
    day: String,
    year: String,
    max_age: String,
    birth_place_code: String,
    birth_place_label: String,
    possible_years: Option<[String; 2]>,
    resolved: Option<String>,
}

/// Whether `name` is in the query string, even with a blank value.
fn submitted(request: &Request, name: &str) -> bool {
    request.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|pair| pair.split('=').next() == Some(name))
    })
}

/// `GET /explore/birth-date-resolver`.
pub async fn show(
    Query(params): Query<Params>,
    places: Inject<BirthPlaces>,
    request: Request,
) -> View {
    let field = |name: &str, value: Option<String>, default: &str| {
        if submitted(&request, name) {
            value.unwrap_or_default().trim().to_owned()
        } else {
            default.to_owned()
        }
    };
    let month = field("month", params.month, DEFAULT_MONTH);
    let day = field("day", params.day, DEFAULT_DAY);
    let year = field("year", params.year, DEFAULT_YEAR);
    let max_age = field("max_age", params.max_age, DEFAULT_MAX_AGE);
    let birth_place_code = field(
        "birth_place_code",
        params.birth_place_code,
        DEFAULT_BIRTH_PLACE,
    );

    let repository = places.current();
    let birth_place_label =
        birthplace_search::label_of(&*repository, &birth_place_code).unwrap_or_default();

    // The year is clamped to 0-99; a non-numeric one counts as blank.
    let two_digit_year = year
        .parse::<i64>()
        .ok()
        .map(|year| year.clamp(0, 99) as i16);
    let possible_years = two_digit_year.map(|year| [1900 + year, 2000 + year]);

    let resolved = possible_years.and_then(|years| {
        let month: i8 = month.parse().ok()?;
        let day: i8 = day.parse().ok()?;
        let max_age: u32 = max_age.parse().ok()?;
        let birth_place_code: BirthPlaceCode = birth_place_code.parse().ok()?;

        let candidates: Vec<Date> = years
            .iter()
            .filter_map(|year| Date::new(*year, month, day).ok())
            .collect();
        let context = BirthDateResolutionContext::new(&candidates, &birth_place_code, &*repository);
        DefaultBirthDateResolver::new(laravel::now().date())
            .with_max_age(max_age)
            .resolve(&context)
    });

    let playground = Playground {
        month,
        day,
        max_age,
        birth_place_code,
        birth_place_label,
        year: two_digit_year.map_or(year, |year| format!("{year:02}")),
        possible_years: possible_years.map(|years| years.map(|year| format!("{year:04}"))),
        resolved: resolved.map(|date| date.to_string()),
    };

    let page = view(
        "explore.birth_date_resolver",
        data! {
            frame => features::frame("birth_date_resolver"),
            playground => playground,
        },
    );
    if request.header("hx-request").is_some() {
        page.fragment("result")
    } else {
        page
    }
}
