use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn up_answers_200(app: Application) {
    app.get("/up").await.assert_ok();
}
