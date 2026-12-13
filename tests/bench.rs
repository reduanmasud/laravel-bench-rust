use laravel::testing::prelude::*;

#[laravel::test]
async fn plaintext_says_hello(app: Application) {
    app.get("/api/plaintext")
        .await
        .assert_ok()
        .assert_see("Hello, World!")
        .assert_header_contains("content-type", "text/plain");
}

#[laravel::test]
async fn json_says_hello(app: Application) {
    app.get("/api/json")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "message": "Hello, World!" }));
}

#[laravel::test]
async fn the_worlds_table_is_seeded(app: Application) {
    app.assert_database_count("worlds", 10_000).await;

    app.get("/api/worlds")
        .await
        .assert_ok()
        .assert_json_count(100)
        .assert_json_path("0.id", 1)
        .assert_json_path("0.randomNumber", 7920)
        .assert_json_path("99.id", 100)
        .assert_json_path("99.randomNumber", 1901);
}

#[laravel::test]
async fn db_returns_one_world(app: Application) {
    app.get("/api/db")
        .await
        .assert_ok()
        .assert_json_path_where("id", |id: u64| (1..=10_000).contains(&id))
        .assert_json_path_where("randomNumber", |n: u64| (1..=10_000).contains(&n));
}

#[laravel::test]
async fn queries_returns_the_requested_count(app: Application) {
    for (path, count) in [
        ("/api/queries?queries=20", 20),
        ("/api/queries", 1),
        ("/api/queries?queries=foo", 1),
        ("/api/queries?queries=0", 1),
        ("/api/queries?queries=501", 500),
    ] {
        app.get(path).await.assert_ok().assert_json_count(count);
    }
}
