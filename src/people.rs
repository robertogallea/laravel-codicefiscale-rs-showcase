//! The People directory: the read side at `/people` and `/people/{id}`.

use codicefiscale::{DefaultBirthDateResolver, Gender, Parser};
use laravel::config::Section;
use laravel::container::Inject;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::view::{View, data, view};
use laravel_codicefiscale::{BirthPlaces, CodiceFiscaleConfig};
use serde::Serialize;

use crate::features;
use crate::models::Person;

/// People per page of the index.
const PER_PAGE: u64 = 10;

/// One row of the index.
#[derive(Serialize)]
struct Row {
    id: i64,
    name: String,
    codice_fiscale: String,
}

/// `GET /people`: the directory, ten per page, ordered by last then first name.
pub async fn index() -> laravel::Result<View> {
    let people: Paginator<Row> = Person::query()
        .order_by(Person::last_name)
        .order_by(Person::first_name)
        .order_by(Person::id)
        .paginate(PER_PAGE)
        .await?
        .map(|person| Row {
            id: person.id,
            name: format!("{} {}", person.first_name, person.last_name),
            codice_fiscale: person.codice_fiscale.as_str().to_owned(),
        });

    Ok(view(
        "people.index",
        data! { frame => features::frame("people"), people => people },
    ))
}

/// What the live re-parse of a stored code shows.
#[derive(Serialize)]
struct Reparse {
    code: String,
    /// `M` or `F`.
    gender: &'static str,
    /// `YYYY-MM-DD`, empty when the code encodes no plausible date.
    birth_date: String,
    /// The birthplace's name; `None` when the code has none attributable.
    birth_place: Option<String>,
}

/// `GET /people/{id}`: the person and a live re-parse of the stored code with
/// the Real repository's `Parser`; 404 for an unknown id.
pub async fn show(
    Params(id): Params<i64>,
    places: Inject<BirthPlaces>,
    config: Section<CodiceFiscaleConfig>,
) -> laravel::Result<View> {
    let person = Person::find(id).await?.or_abort(404)?;

    let resolver =
        DefaultBirthDateResolver::new(laravel::now().date()).with_max_age(config.max_age);
    let parsed = Parser::with_resolver(places.current(), resolver)
        .parse(person.codice_fiscale.codice_fiscale());
    let reparse = Reparse {
        code: person.codice_fiscale.as_str().to_owned(),
        gender: if parsed.gender() == Gender::Female {
            "F"
        } else {
            "M"
        },
        birth_date: parsed
            .birth_date()
            .map(|date| date.to_string())
            .unwrap_or_default(),
        birth_place: parsed.birth_place().map(|place| place.name().to_owned()),
    };

    Ok(view(
        "people.show",
        data! {
            frame => features::frame("people"),
            person => format!("{} {}", person.first_name, person.last_name),
            reparse => reparse,
        },
    ))
}
