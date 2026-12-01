//! Regenerates the committed fixture dataset, `tests/fixtures/places.json`.
//!
//! The records are the ones of the PHP showcase's test repository
//! (`tests/Support/InMemoryBirthPlaceRepository.php`), plus `F839` and `L219`
//! for the demo profiles. `X999` is absent on purpose: it is the code that
//! never existed. Run it with
//!
//! ```text
//! cargo run --example build_fixture_dataset
//! ```
//!
//! It writes the file in the core's versioned format, with a fixed header so
//! the output is byte-for-byte reproducible.

use std::collections::BTreeMap;
use std::path::PathBuf;

use codicefiscale::sources::{
    ANPR_COMUNI, ISTAT_HISTORICAL_COUNTRIES, ISTAT_SUPPRESSED_COMUNI, MAECI_STATI_ESTERI,
    PHP_PARITY_VERSION,
};
use codicefiscale::{BirthPlace, BirthPlaceDataset, DatasetHeader};
use laravel::time::civil::{Date, date};

fn code(value: &str) -> codicefiscale::BirthPlaceCode {
    value.parse().expect("a valid birthplace code")
}

fn comune(
    place: &str,
    name: &str,
    province: &str,
    istat: &str,
    from: Date,
    to: Option<Date>,
) -> BirthPlace {
    BirthPlace::Domestic {
        code: code(place),
        name: name.to_owned(),
        province: province.to_owned(),
        istat_code: Some(istat.to_owned()),
        valid_from: from,
        valid_to: to,
    }
}

fn country(place: &str, name: &str, iso: &str, from: Date) -> BirthPlace {
    BirthPlace::Foreign {
        code: code(place),
        name: name.to_owned(),
        country: iso.parse().expect("a valid ISO alpha-3 code"),
        valid_from: from,
        valid_to: None,
    }
}

fn places() -> Vec<BirthPlace> {
    let epoch = date(1861, 1, 1);
    vec![
        // Two eras sharing one code, same name, different province: a
        // synthetic stand-in for a comune that changed province.
        comune(
            "F205",
            "Milano",
            "XX",
            "015146",
            epoch,
            Some(date(1900, 1, 1)),
        ),
        comune("F205", "Milano", "MI", "015146", date(1900, 1, 1), None),
        comune("H501", "Roma", "RM", "058091", epoch, None),
        comune("F839", "Napoli", "NA", "063049", epoch, None),
        comune("L219", "Torino", "TO", "001272", epoch, None),
        country("Z404", "Stati Uniti d'America", "USA", epoch),
        // Valid only from 1990: "existed, wrong date".
        country("Z999", "Nuova Nazione", "ZZZ", date(1990, 1, 1)),
        // Ceased to exist before today: the resolver's birthplace tie-break.
        comune(
            "Y001",
            "Comune Storico",
            "ZZ",
            "999999",
            epoch,
            Some(date(1950, 1, 1)),
        ),
        // G698: renamed Piperno to Priverno on 1928-09-09, then moved from
        // Roma to Latina on 1934-10-26.
        comune(
            "G698",
            "Piperno",
            "RM",
            "058929",
            date(1871, 1, 15),
            Some(date(1928, 9, 9)),
        ),
        comune(
            "G698",
            "Priverno",
            "RM",
            "058929",
            date(1928, 9, 9),
            Some(date(1934, 10, 26)),
        ),
        comune("G698", "Priverno", "LT", "059019", date(1934, 10, 26), None),
    ]
}

fn main() {
    let sources: BTreeMap<String, Date> = [
        (ANPR_COMUNI, date(2026, 1, 15)),
        (ISTAT_SUPPRESSED_COMUNI, date(2026, 1, 12)),
        (MAECI_STATI_ESTERI, date(2026, 1, 12)),
        (ISTAT_HISTORICAL_COUNTRIES, date(2026, 1, 12)),
    ]
    .into_iter()
    .map(|(name, day)| (name.to_owned(), day))
    .collect();
    let header = DatasetHeader {
        sources,
        php_parity_version: PHP_PARITY_VERSION.to_owned(),
    };
    let path = std::env::args_os().nth(1).map_or_else(
        || {
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/places.json"
            ))
        },
        PathBuf::from,
    );
    std::fs::create_dir_all(path.parent().expect("the path has a parent"))
        .expect("the directory is created");
    BirthPlaceDataset::new(header, places())
        .save(&path)
        .expect("the dataset is written");
    println!("Wrote {}", path.display());
}
