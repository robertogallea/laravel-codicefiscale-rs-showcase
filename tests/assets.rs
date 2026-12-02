use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_layout_loads_the_stylesheet_and_the_vendored_scripts(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<link rel="stylesheet" href="/css/app.css">"#)
        .assert_see_html(r#"<script src="/js/htmx.min.js" defer></script>"#)
        .assert_see_html(r#"<script src="/js/alpine.min.js" defer></script>"#);
}

#[laravel::test]
async fn htmx_is_vendored_at_its_pinned_version(app: Application) {
    let response = app.get("/js/htmx.min.js").await;
    response.assert_ok().assert_see("2.0.8");
}

#[laravel::test]
async fn alpine_is_vendored_at_its_pinned_version(app: Application) {
    let response = app.get("/js/alpine.min.js").await;
    response.assert_ok().assert_see("3.15.2");
}

#[laravel::test]
async fn the_theme_script_is_served(app: Application) {
    app.get("/js/theme.js")
        .await
        .assert_ok()
        .assert_see("localStorage");
}

#[laravel::test]
async fn the_fonts_are_served_from_the_app(app: Application) {
    for font in ["space-grotesk-400", "newsreader-400", "ibm-plex-mono-400"] {
        app.get(format!("/fonts/{font}.woff2")).await.assert_ok();
    }
}

#[laravel::test]
async fn htmx_requests_carry_the_csrf_token(app: Application) {
    let response = app.get("/").await;
    let token = response.text();
    let token = token
        .split(r#"<meta name="csrf-token" content=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the layout exposes the CSRF token")
        .to_owned();
    assert!(!token.is_empty());

    response.assert_see_html(&format!(r#"hx-headers='{{"X-CSRF-TOKEN": "{token}"}}'"#));
}
