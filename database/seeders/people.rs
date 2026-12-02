//! The People directory's seeders.

use codicefiscale::{BirthPlaceCode, Gender, Generator, Person as PersonValue};
use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil::Date;
use laravel_codicefiscale::CodiceFiscaleColumn;

use crate::models::Person;

/// One of the production seeder's profiles.
struct Profile {
    first: &'static str,
    last: &'static str,
    birth_date: (i16, i8, i8),
    place: &'static str,
    gender: Gender,
}

const PROFILES: [Profile; 3] = [
    Profile {
        first: "Mario",
        last: "Rossi",
        birth_date: (1985, 4, 12),
        place: "F205",
        gender: Gender::Male,
    },
    Profile {
        first: "Giulia",
        last: "Bianchi",
        birth_date: (1990, 9, 23),
        place: "F839",
        gender: Gender::Female,
    },
    Profile {
        first: "Luca",
        last: "Verdi",
        birth_date: (1978, 12, 1),
        place: "L219",
        gender: Gender::Male,
    },
];

/// Creates the three profiles, keyed on the code, so running it again leaves
/// exactly the same three rows. Their codes are computed with the `Generator`.
pub async fn demo_profiles() -> laravel::Result<()> {
    for profile in PROFILES {
        let (year, month, day) = profile.birth_date;
        let subject = PersonValue::new(
            profile.first,
            profile.last,
            Date::new(year, month, day)?,
            profile.place.parse::<BirthPlaceCode>()?,
            profile.gender,
        );
        let code = CodiceFiscaleColumn::from(Generator::new().generate(&subject)?);

        Person::first_or_create(
            Person::codice_fiscale.eq(&code),
            create!(Person {
                first_name: profile.first.to_owned(),
                last_name: profile.last.to_owned(),
                ..
            }),
        )
        .await?;
    }

    Ok(())
}

/// The production seeder, `people`: what the container entrypoint runs.
#[seeder]
pub async fn people() -> laravel::Result<()> {
    demo_profiles().await
}

/// The development seeder, `dev_people`: twenty people whose codes come from
/// the adapter's `fake_codice_fiscale`.
#[cfg(feature = "dev-seed")]
#[seeder]
pub async fn dev_people() -> laravel::Result<()> {
    Person::factory().count(20).create().await?;

    Ok(())
}
