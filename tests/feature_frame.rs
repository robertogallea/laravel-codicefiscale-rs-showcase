use app::features;
use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_feature_page_shows_its_quadro_eyebrow_and_position(app: Application) {
    app.get("/explore/omocodia")
        .await
        .assert_ok()
        .assert_see("Quadro OM")
        .assert_see("4 of 9");
}

#[laravel::test]
async fn the_rail_links_to_the_neighbouring_features_and_back_to_the_card(app: Application) {
    app.get("/explore/omocodia")
        .await
        .assert_ok()
        .assert_see_in_order(&[
            "Previous",
            "Person matching",
            "Back to the card",
            "Next",
            "Repository-swap demo",
        ])
        .assert_see_html(r#"href="/?mode=decode&amp;match=1""#)
        .assert_see_html(r#"href="/explore/repositories""#)
        .assert_see_html(r#"href="/" data-rail="back""#);
}

#[laravel::test]
async fn the_frame_is_in_italian_after_switching(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/explore/omocodia")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Quadro OM")
        .assert_see("4 di 9")
        .assert_see_in_order(&[
            "Precedente",
            "Verifica con una persona",
            "Torna alla tessera",
            "Successivo",
            "Demo scambio repository",
        ]);
}

#[test]
fn the_rail_wraps_around_at_both_ends() {
    let first = features::frame("calculate");
    assert_eq!(first.position, 1);
    assert_eq!(first.total, 9);
    assert_eq!(first.prev.key, "people");
    assert_eq!(first.next.key, "decode");

    let last = features::frame("people");
    assert_eq!(last.position, 9);
    assert_eq!(last.prev.key, "validation_rule");
    assert_eq!(last.next.key, "calculate");
}
