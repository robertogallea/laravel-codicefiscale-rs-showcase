//! The showcase's persisted models.

use laravel::model::model;
use laravel::time::Timestamp;
use laravel_codicefiscale::CodiceFiscaleColumn;

/// A Person (record): the People directory's row. Its codice fiscale is kept
/// in the canonical form by the adapter's column type.
#[model(table = "people")]
pub struct Person {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub codice_fiscale: CodiceFiscaleColumn,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[cfg(feature = "dev-seed")]
mod factory {
    use laravel::model::{Faker, IntoCreate, create, factory};
    use laravel_codicefiscale::{CodiceFiscaleColumn, fake_codice_fiscale};

    use super::Person;

    #[factory(Person)]
    pub struct PersonFactory;

    impl PersonFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Person> {
            create!(Person {
                first_name: fake.first_name(),
                last_name: fake.last_name(),
                codice_fiscale: CodiceFiscaleColumn::from(fake_codice_fiscale(fake)),
            })
        }
    }
}
