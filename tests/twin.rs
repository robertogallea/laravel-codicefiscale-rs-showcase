use laravel::Application;
use laravel::testing::prelude::*;

const PHP_SHOWCASE: &str = "https://laravel-codicefiscale-showcase.onrender.com";

fn with_twin_at_example_test() -> Application {
    app::testing::builder()
        .with_env("SHOWCASE_TWIN_URL", "https://php.example.test/")
        .create()
}

#[laravel::test]
async fn the_header_links_to_the_php_showcase_at_the_same_path(app: Application) {
    app.get("/")
        .await
        .assert_see_html(&format!(r#"href="{PHP_SHOWCASE}/""#));
}

#[laravel::test]
async fn the_twin_link_keeps_the_query_string(app: Application) {
    app.get("/?mode=decode&match=1")
        .await
        .assert_see_html(&format!(
            r#"href="{PHP_SHOWCASE}/?mode=decode&amp;match=1""#
        ));
}

#[laravel::test(app = with_twin_at_example_test)]
async fn the_twin_base_url_comes_from_configuration(app: Application) {
    app.get("/?mode=decode")
        .await
        .assert_see_html(r#"href="https://php.example.test/?mode=decode""#)
        .assert_dont_see(PHP_SHOWCASE);
}
