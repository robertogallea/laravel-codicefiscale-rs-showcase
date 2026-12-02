//! The Repository-swap Explore page, driven like a browser: one fixed code
//! resolved through the Real repository and the Demo repository.

use app::repository_swap::DemoBirthPlaceRepository;
use codicefiscale::{BirthPlaceCode, BirthPlaceRepository};
use laravel::Application;
use laravel::testing::prelude::*;

const CODE: &str = "RSSMRA95E05X001A";

fn code(value: &str) -> BirthPlaceCode {
    value.parse().expect("a birthplace code")
}

fn date(value: &str) -> laravel::time::civil::Date {
    value.parse().expect("a date")
}

#[laravel::test]
async fn the_page_opens_on_the_demo_repository_and_resolves_the_code_to_atlantis(app: Application) {
    app.get("/explore/repositories")
        .await
        .assert_ok()
        .assert_see("Swap birthplace repositories")
        .assert_see("Demonstration code")
        .assert_see(CODE)
        .assert_see_html("data-codice-fiscale-breakdown")
        .assert_see_html(r#"data-decoded="gender">Male<"#)
        .assert_see_html(r#"data-decoded="birth_date">1995-05-05<"#)
        .assert_see_html(r#"data-decoded="birth_place">Atlantis<"#)
        .assert_dont_see("data-decode-error");
}

#[laravel::test]
async fn the_real_repository_does_not_know_the_birthplace(app: Application) {
    app.get("/explore/repositories?repository=real")
        .await
        .assert_ok()
        .assert_see(CODE)
        .assert_see_html("data-decode-error")
        .assert_see("The encoded birthplace code isn&#039;t recognized.")
        .assert_dont_see("data-decoded")
        .assert_dont_see("data-codice-fiscale-breakdown");
}

#[laravel::test]
async fn the_demonstration_code_is_the_same_under_both_repositories(app: Application) {
    for repository in ["demo", "real"] {
        let body = app
            .get(format!("/explore/repositories?repository={repository}"))
            .await
            .text();
        assert!(body.contains(&format!(r#"data-demonstration-code>{CODE}<"#)));
    }
}

#[laravel::test]
async fn the_switch_marks_the_chosen_repository_and_links_to_the_other(app: Application) {
    app.get("/explore/repositories")
        .await
        .assert_see("Real repository (ANPR/MAECI data)")
        .assert_see("Demo repository (fictional places)")
        .assert_see_html(r#"data-repository="demo" aria-checked="true""#)
        .assert_see_html(r#"data-repository="real" aria-checked="false""#)
        .assert_see_html(r#"href="/explore/repositories?repository=real""#);

    app.get("/explore/repositories?repository=real")
        .await
        .assert_see_html(r#"data-repository="real" aria-checked="true""#)
        .assert_see_html(r#"href="/explore/repositories?repository=demo""#);
}

#[laravel::test]
async fn an_unknown_repository_falls_back_to_the_demo(app: Application) {
    app.get("/explore/repositories?repository=nope")
        .await
        .assert_ok()
        .assert_see_html(r#"data-decoded="birth_place">Atlantis<"#);
}

#[laravel::test]
async fn the_notice_names_the_fictional_places_and_the_frame_shows_rs_and_5_of_9(app: Application) {
    app.get("/explore/repositories")
        .await
        .assert_see("Atlantis, Narnia, Wakanda")
        .assert_see("Calculate and Decode always use the Real repository")
        .assert_see("Quadro RS")
        .assert_see("5 of 9")
        .assert_see_in_order(&["Previous", "Omocodia playground", "Next"]);
}

#[laravel::test]
async fn the_page_is_in_italian_after_switching(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/explore/repositories")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Atlantide, Narnia, Wakanda")
        .assert_see("Calcola e Decodifica usano sempre il repository reale")
        .assert_see("Quadro RS")
        .assert_see("5 di 9")
        .assert_see("Repository reale (dati ANPR/MAECI)")
        .assert_see_html(r#"data-decoded="gender">Maschio<"#)
        .assert_see_html(r#"data-decoded="birth_place">Atlantis<"#);

    app.get("/explore/repositories?repository=real")
        .with_cookies_from(&switched)
        .await
        .assert_see("Il codice del luogo di nascita codificato non è riconosciuto.");

    app.get(format!("/?mode=decode&cf={CODE}"))
        .with_cookies_from(&switched)
        .await
        .assert_see_html("data-decode-error")
        .assert_see("Il codice del luogo di nascita codificato non è riconosciuto.");
}

#[laravel::test]
async fn the_hero_tool_never_uses_the_demo_repository(app: Application) {
    app.get(format!("/?mode=decode&cf={CODE}"))
        .await
        .assert_ok()
        .assert_see_html("data-decode-error")
        .assert_see("The encoded birthplace code isn&#039;t recognized.")
        .assert_dont_see("Atlantis");

    // Whatever the Explore page showed before.
    app.get("/explore/repositories").await.assert_ok();
    app.get(format!("/?cf={CODE}"))
        .await
        .assert_dont_see("Atlantis");
}

#[test]
fn the_demo_repository_holds_three_foreign_places_valid_since_the_epoch() {
    let repository = DemoBirthPlaceRepository::new();
    let today = date("2026-01-01");

    for (place_code, name, country) in [
        ("X001", "Atlantis", "ATL"),
        ("X002", "Narnia", "NAR"),
        ("X003", "Wakanda", "WKD"),
    ] {
        let eras = repository.eras(&code(place_code));
        assert_eq!(eras.len(), 1, "{place_code}");
        let place = &eras[0];
        assert_eq!(place.name(), name);
        assert!(!place.is_domestic());
        assert_eq!(place.country().map(|c| c.as_str()), Some(country));
        assert_eq!(place.valid_from(), date("0001-01-01"));
        assert_eq!(place.valid_to(), None);
        assert_eq!(
            repository.find(&code(place_code), today),
            Some(place.clone())
        );
        assert!(repository.is_attributable(&code(place_code), today));
    }
    assert!(repository.eras(&code("Z100")).is_empty());
    assert_eq!(repository.find(&code("F205"), today), None);
}

#[test]
fn the_demo_repository_searches_by_case_insensitive_substring_honouring_on_and_limit() {
    let repository = DemoBirthPlaceRepository::new();
    let names = |found: Vec<codicefiscale::BirthPlace>| {
        found
            .iter()
            .map(|p| p.name().to_owned())
            .collect::<Vec<_>>()
    };

    assert_eq!(names(repository.search("AtLa", None, None)), ["Atlantis"]);
    assert_eq!(names(repository.search("a", None, None)).len(), 3);
    assert_eq!(names(repository.search("a", None, Some(2))).len(), 2);
    assert!(repository.search("zzz", None, None).is_empty());
    assert_eq!(
        names(repository.search("narnia", Some(date("2000-01-01")), None)),
        ["Narnia"]
    );
}
