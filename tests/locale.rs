use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_is_in_italian_after_switching_and_the_choice_persists(app: Application) {
    let switched = app.get("/locale/it").await;

    // A later request, carrying only the cookies the browser kept.
    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see(r#"<html lang="it">"#)
        .assert_see("Scheda dimostrativa")
        .assert_see("Una vetrina di tutte le funzionalità di laravel-codicefiscale, in Rust.")
        .assert_see("Esplora tutte le funzionalità")
        .assert_see_in_order(&[
            "CF·1", "Calcola",
            "CF·2", "Decodifica",
            "CF·3", "Verifica con una persona",
            "OM", "Playground omocodia",
            "RS", "Demo scambio repository",
            "BD", "Playground risoluzione anno di nascita",
            "BH", "Storia dei luoghi di nascita",
            "VR", "La regola di validazione elementare",
            "PD", "Rubrica delle persone",
        ])
        .assert_see("Genera un codice fiscale a partire da nome, data di nascita, sesso e luogo di nascita.");
}

#[laravel::test]
async fn the_locale_persists_across_several_requests(app: Application) {
    let switched = app.get("/locale/it").await;
    let first = app.get("/").with_cookies_from(&switched).await;
    first.assert_see("Scheda dimostrativa");

    app.get("/")
        .with_cookies_from(&first)
        .await
        .assert_see("Scheda dimostrativa");
}

#[laravel::test]
async fn switching_back_to_english_works(app: Application) {
    let italian = app.get("/locale/it").await;
    let english = app.get("/locale/en").with_cookies_from(&italian).await;

    app.get("/")
        .with_cookies_from(&english)
        .await
        .assert_see(r#"<html lang="en">"#)
        .assert_see("Demonstration card");
}

#[laravel::test]
async fn the_page_is_english_when_the_session_holds_an_unsupported_locale(app: Application) {
    app.get("/")
        .with_session(serde_json::json!({ "locale": "fr" }))
        .await
        .assert_ok()
        .assert_see("Demonstration card");
}

#[laravel::test]
async fn switching_locale_redirects_back_to_the_previous_page(app: Application) {
    app.get("/locale/it")
        .from("/?mode=decode")
        .await
        .assert_redirect_back();
}

#[laravel::test]
async fn an_unsupported_locale_is_a_404(app: Application) {
    app.get("/locale/fr").await.assert_not_found();
}

#[laravel::test]
async fn the_switch_highlights_the_active_locale(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<a href="/locale/en" aria-current="true""#)
        .assert_see_html(r#"<a href="/locale/it" class="#);

    let switched = app.get("/locale/it").await;
    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_see_html(r#"<a href="/locale/it" aria-current="true""#)
        .assert_see_html(r#"<a href="/locale/en" class="#);
}

#[laravel::test]
async fn the_theme_menu_offers_light_dark_and_system(app: Application) {
    app.get("/")
        .await
        .assert_see_in_order(&["Theme", "Light", "Dark", "System"]);

    let switched = app.get("/locale/it").await;
    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_see_in_order(&["Tema", "Chiaro", "Scuro", "Sistema"]);
}
