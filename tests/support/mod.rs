//! Shared helpers of the People tests.

#![allow(dead_code)]

use app::models::Person;
use codicefiscale::{BirthPlaceCode, Gender, Generator, Person as PersonValue};
use laravel::model::create;
use laravel::time::civil::Date;
use laravel_codicefiscale::CodiceFiscaleColumn;

/// The codice fiscale the `Generator` computes for these details.
pub fn code_for(first: &str, last: &str, year: i16, month: i8, day: i8, place: &str) -> String {
    let subject = PersonValue::new(
        first,
        last,
        Date::new(year, month, day).expect("a date"),
        place.parse::<BirthPlaceCode>().expect("a place code"),
        Gender::Male,
    );
    Generator::new()
        .generate(&subject)
        .expect("a code")
        .as_str()
        .to_owned()
}

/// Stores a Person (record) with this name; the code is computed from the name
/// and `day`, so distinct `day`s (1 to 28) give distinct codes.
pub async fn add_person(first: &str, last: &str, day: i8) -> laravel::Result<Person> {
    let code = code_for(first, last, 1990, 1, day, "F205");
    store(first, last, &code).await
}

/// Stores a Person (record) with exactly this code.
pub async fn store(first: &str, last: &str, code: &str) -> laravel::Result<Person> {
    create!(Person {
        first_name: first.to_owned(),
        last_name: last.to_owned(),
        codice_fiscale: code.parse::<CodiceFiscaleColumn>()?,
    })
    .await
}
