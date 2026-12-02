//! The birthplace option search, over a small in-memory repository of its own.

use app::birthplace_search::{BirthPlaceOption, search};
use codicefiscale::{BirthPlace, InMemoryBirthPlaceRepository};
use laravel::time::civil::{Date, date};

fn comune(code: &str, name: &str, from: Date, to: Option<Date>) -> BirthPlace {
    BirthPlace::Domestic {
        code: code.parse().unwrap(),
        name: name.to_owned(),
        province: "XX".to_owned(),
        istat_code: None,
        valid_from: from,
        valid_to: to,
    }
}

fn repository(places: Vec<BirthPlace>) -> InMemoryBirthPlaceRepository {
    InMemoryBirthPlaceRepository::new(places)
}

fn labels(options: &[BirthPlaceOption]) -> Vec<&str> {
    options.iter().map(|option| option.label.as_str()).collect()
}

#[test]
fn an_empty_or_blank_query_gives_no_options() {
    let repository = repository(vec![comune("A001", "Alfa", date(1861, 1, 1), None)]);

    assert!(search(&repository, "").is_empty());
    assert!(search(&repository, "   ").is_empty());
}

#[test]
fn exact_names_come_first_then_prefixes_then_substrings_alphabetical_within_each_tier() {
    let epoch = date(1861, 1, 1);
    let repository = repository(vec![
        comune("A001", "Sanremo", epoch, None),
        comune("A002", "Santa Fe", epoch, None),
        comune("A003", "Bassano", epoch, None),
        comune("A004", "San", epoch, None),
        comune("A005", "Santo Stefano", epoch, None),
        comune("A006", "Cassano", epoch, None),
        comune("A007", "Sanna", epoch, None),
    ]);

    let options = search(&repository, "san");

    assert_eq!(
        labels(&options),
        [
            "San (A004)",
            "Sanna (A007)",
            "Sanremo (A001)",
            "Santa Fe (A002)",
            "Santo Stefano (A005)",
            "Bassano (A003)",
            "Cassano (A006)",
        ]
    );
}

#[test]
fn names_match_without_regard_to_case_or_accents() {
    let repository = repository(vec![comune("A001", "Forlì", date(1861, 1, 1), None)]);

    assert_eq!(labels(&search(&repository, " FORLI ")), ["Forlì (A001)"]);
}

#[test]
fn a_code_shaped_query_offers_that_place_first_even_when_no_name_matches() {
    let epoch = date(1861, 1, 1);
    let repository = repository(vec![
        comune("F205", "Milano", epoch, None),
        comune("A001", "Villa F205", epoch, None),
    ]);

    let options = search(&repository, "f205");

    assert_eq!(labels(&options), ["Milano (F205)", "Villa F205 (A001)"]);
}

#[test]
fn a_code_shaped_query_matching_nothing_gives_no_options() {
    let repository = repository(vec![comune("A001", "Alfa", date(1861, 1, 1), None)]);

    assert!(search(&repository, "X999").is_empty());
}

#[test]
fn a_place_with_several_eras_appears_once_under_its_latest_name() {
    let repository = repository(vec![
        comune("G698", "Piperno", date(1871, 1, 15), Some(date(1928, 9, 9))),
        comune("G698", "Priverno", date(1928, 9, 9), None),
    ]);

    assert_eq!(labels(&search(&repository, "pri")), ["Priverno (G698)"]);
    assert_eq!(labels(&search(&repository, "G698")), ["Priverno (G698)"]);
}

#[test]
fn at_most_ten_options_are_offered() {
    let places = (0..15)
        .map(|n| {
            comune(
                &format!("B{n:03}"),
                &format!("Borgo {n:02}"),
                date(1861, 1, 1),
                None,
            )
        })
        .collect();
    let repository = repository(places);

    let options = search(&repository, "borgo");

    assert_eq!(options.len(), 10);
    assert_eq!(options[0].label, "Borgo 00 (B000)");
    assert_eq!(options[9].label, "Borgo 09 (B009)");
}

#[test]
fn an_option_carries_its_code() {
    let repository = repository(vec![comune("A001", "Alfa", date(1861, 1, 1), None)]);

    assert_eq!(search(&repository, "alf")[0].code, "A001");
}
