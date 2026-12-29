use laravel::testing::prelude::*;

#[laravel::test]
async fn opens_a_shareable_scene(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Horizon")
        .equals("theme", "amber");
    app.get("/scene/indigo/19")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("seed", 19)
        .equals("theme", "indigo");
}

#[laravel::test]
async fn download_is_the_same_artwork_as_the_preview(app: Application) {
    let preview = app.get("/art/alpine/19").await;
    preview
        .assert_ok()
        .assert_header("content-type", "image/svg+xml")
        .assert_see_html("3840");
    let download = app.get("/art/alpine/19/download").await;
    download.assert_ok().assert_download("horizon-19.svg");
    assert_eq!(preview.bytes(), download.bytes());
    assert_ne!(preview.bytes(), app.get("/art/alpine/20").await.bytes());
    assert_ne!(preview.bytes(), app.get("/art/rose/19").await.bytes());
}

#[laravel::test]
async fn rejects_unknown_themes_and_invalid_seeds(app: Application) {
    app.get("/art/unknown/42").await.assert_not_found();
    app.get("/scene/amber/-1").await.assert_not_found();
    app.get("/art/forest/4294967296/download")
        .await
        .assert_not_found();
}
