use app::locale::Locale;
use app::translator;
use codicefiscale::{CodiceFiscale, OmocodiaPositions};
use laravel::Application;
use laravel::testing::prelude::*;

const CANONICAL: &str = "RSSMRA95E05F205Z";
const KEYS: [&str; 7] = [
    "year_1",
    "year_2",
    "day_1",
    "day_2",
    "birthplace_1",
    "birthplace_2",
    "birthplace_3",
];

fn switch(key: &str, on: bool) -> String {
    format!(r#"data-position="{key}" aria-checked="{on}""#)
}

/// The switch pattern a rendered page shows, as seven booleans.
fn pattern(body: &str) -> Vec<bool> {
    KEYS.iter()
        .map(|key| {
            if body.contains(&switch(key, true)) {
                true
            } else {
                assert!(body.contains(&switch(key, false)), "no switch for {key}");
                false
            }
        })
        .collect()
}

#[laravel::test]
async fn the_page_arrives_with_the_sample_code_loaded(app: Application) {
    app.get("/explore/omocodia")
        .await
        .assert_ok()
        .assert_see(r#"value="RSSMRA95E05F205Z""#)
        .assert_see("Canonical form")
        .assert_see("0 / 7")
        .assert_see("Year (1st digit)")
        .assert_see("Birthplace code (3rd digit)")
        .assert_see("Equivalent to canonical form")
        .assert_see("Yes");
}

#[laravel::test]
async fn a_level_zero_code_is_its_own_canonical_form(app: Application) {
    let body = app
        .get("/explore/omocodia?code=RSSMRA95E05F205Z")
        .await
        .text();
    assert!(body.contains("0 / 7"));
    assert!(body.contains(&format!(">{CANONICAL}</dd>")));
    assert_eq!(pattern(&body), vec![false; 7]);
}

#[laravel::test]
async fn a_level_one_variant_shows_its_canonical_form_and_level(app: Application) {
    // The last digit of the birthplace code substituted.
    let body = app
        .get("/explore/omocodia?code=RSSMRA95E05F20RU")
        .await
        .text();
    assert!(body.contains("1 / 7"));
    assert!(body.contains(&format!(">{CANONICAL}</dd>")));
    assert_eq!(
        pattern(&body),
        vec![false, false, false, false, false, false, true]
    );
    // The variant shown is the loaded code itself.
    assert!(body.contains(">RSSMRA95E05F20RU</dd>"));
}

#[laravel::test]
async fn load_checks_the_format_only_not_the_check_character(app: Application) {
    // Right format, wrong check character.
    app.get("/explore/omocodia?code=RSSMRA95E05F205A")
        .await
        .assert_ok()
        .assert_see("Canonical form")
        .assert_see(">RSSMRA95E05F205Z</dd>")
        .assert_dont_see("not a well-formed");
}

#[laravel::test]
async fn a_malformed_code_shows_only_the_format_error(app: Application) {
    app.get("/explore/omocodia?code=ABC")
        .await
        .assert_ok()
        .assert_see("This is not a well-formed codice fiscale (wrong length or characters).")
        .assert_dont_see("Canonical form")
        .assert_dont_see("Substitution level")
        .assert_dont_see("Variant code")
        .assert_dont_see("Year (1st digit)");
}

#[laravel::test]
async fn submitting_a_blank_code_shows_the_format_error(app: Application) {
    app.get("/explore/omocodia?code=")
        .await
        .assert_ok()
        .assert_see("This is not a well-formed codice fiscale (wrong length or characters).")
        .assert_dont_see("Canonical form");
}

#[laravel::test]
async fn flipping_a_switch_shows_an_equivalent_variant_and_flipping_back_restores_the_code(
    app: Application,
) {
    let body = app
        .get("/explore/omocodia?code=RSSMRA95E05F205Z&switches=0000001")
        .await
        .text();
    assert!(
        body.contains(">RSSMRA95E05F20RU</dd>"),
        "variant of position 14"
    );
    assert!(body.contains(&switch("birthplace_3", true)));
    assert!(body.contains(r#"data-equivalent="yes""#));

    let back = app
        .get("/explore/omocodia?code=RSSMRA95E05F205Z&switches=0000000")
        .await
        .text();
    assert!(back.contains(">RSSMRA95E05F205Z</dd>"));
    assert!(back.contains(r#"data-equivalent="yes""#));
}

#[laravel::test]
async fn each_switch_links_to_the_page_with_that_switch_flipped(app: Application) {
    app.get("/explore/omocodia?code=RSSMRA95E05F205Z&switches=0000001")
        .await
        .assert_see_html(r#"href="/explore/omocodia?code=RSSMRA95E05F205Z&amp;switches=1000001""#)
        .assert_see_html(r#"href="/explore/omocodia?code=RSSMRA95E05F205Z&amp;switches=0000000""#);
}

#[laravel::test]
async fn all_seven_switches_on_give_level_seven(app: Application) {
    let body = app
        .get("/explore/omocodia?code=RSSMRA95E05F205Z&switches=1111111")
        .await
        .text();
    assert_eq!(pattern(&body), vec![true; 7]);
    let all = CodiceFiscale::try_from(CANONICAL)
        .unwrap()
        .omocodia_variant(OmocodiaPositions::ALL);
    assert!(body.contains(&format!(">{}</dd>", all.as_str())));
    assert!(body.contains(r#"data-equivalent="yes""#));
    // The loaded code's own level is unchanged by the switches...
    assert!(body.contains("0 / 7"));
    // ...and loading that variant gives level 7.
    let reloaded = app
        .get(format!("/explore/omocodia?code={}", all.as_str()))
        .await
        .text();
    assert!(reloaded.contains("7 / 7"));
    assert!(reloaded.contains(&format!(">{CANONICAL}</dd>")));
}

#[laravel::test]
async fn all_128_variants_map_to_distinct_switch_patterns_matching_their_level(app: Application) {
    let canonical = CodiceFiscale::try_from(CANONICAL).unwrap();
    let mut seen = std::collections::HashSet::new();

    for variant in canonical.omocodia_variants() {
        let body = app
            .get(format!("/explore/omocodia?code={}", variant.as_str()))
            .await
            .text();
        let shown = pattern(&body);
        assert_eq!(
            shown.iter().filter(|on| **on).count() as u32,
            variant.omocodia_level(),
            "{variant}"
        );
        assert!(body.contains(&format!(">{CANONICAL}</dd>")), "{variant}");
        assert!(seen.insert(shown), "{variant} repeats a pattern");
    }
    assert_eq!(seen.len(), 128);
}

#[laravel::test]
async fn an_invalid_switch_string_falls_back_to_the_loaded_codes_own_pattern(app: Application) {
    let body = app
        .get("/explore/omocodia?code=RSSMRA95E05F20RU&switches=zzz")
        .await
        .text();
    assert_eq!(
        pattern(&body),
        vec![false, false, false, false, false, false, true]
    );
}

#[laravel::test]
async fn the_page_is_in_italian_after_switching(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/explore/omocodia")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Forma canonica")
        .assert_see("Livello di sostituzione")
        .assert_see("Anno (1° cifra)")
        .assert_see("Equivalente alla forma canonica")
        .assert_see("Sì");

    app.get("/explore/omocodia?code=ABC")
        .with_cookies_from(&switched)
        .await
        .assert_see("Non è un codice fiscale ben formato (lunghezza o caratteri errati).")
        .assert_dont_see("Forma canonica");
}

#[test]
fn every_omocodia_message_exists_in_both_locales() {
    for key in translator::keys(Locale::En).filter(|key| key.starts_with("messages.omocodia.")) {
        assert!(
            translator::keys(Locale::It).any(|it| it == key),
            "{key} is missing in it"
        );
    }
}
