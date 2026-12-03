use laravel::testing::prelude::*;

#[laravel::test]
async fn missing_pages_render_the_inertia_error_component(app: Application) {
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn the_starter_demo_routes_are_gone(app: Application) {
    app.get("/api/version").await.assert_not_found();
}
