use app::http::handlers::todos;
use app::models::{TODO_PAGE_SIZE, TODO_SEED_COUNT, Todo};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_todos_table_is_seeded(app: Application) -> laravel::Result<()> {
    app.assert_database_count("todos", TODO_SEED_COUNT).await;
    app.assert_database_has(
        "todos",
        json!({ "id": 1, "title": "Early cleanup 1", "completed_at": null }),
    )
    .await;
    assert!(Todo::find_or_fail(3).await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_newest_todos(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.get("/todos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("search", "")
        .has_count("todos", TODO_PAGE_SIZE as usize)
        .equals("todos.0.id", todo.id);

    Ok(())
}

#[laravel::test]
async fn todos_can_be_searched_by_title(app: Application) -> laravel::Result<()> {
    app.post("/todos")
        .form([("title", "Record the video")])
        .await
        .assert_redirect_to(route!(todos::index)?);

    app.get("/todos?search=the+video")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("search", "the video")
        .has_count("todos", 1)
        .equals("todos.0.title", "Record the video");

    Ok(())
}

#[laravel::test]
async fn a_search_shows_the_newest_matching_todos(app: Application) {
    app.get("/todos?search=invoice")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("todos", TODO_PAGE_SIZE as usize)
        .equals("todos.0.title", "Hard invoice 9997");
}

#[laravel::test]
async fn a_todo_can_be_added(app: Application) -> laravel::Result<()> {
    app.post("/todos")
        .form([("title", "Buy milk")])
        .await
        .assert_redirect_to(route!(todos::index)?);

    app.assert_database_has("todos", json!({ "title": "Buy milk", "completed_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_todo_needs_a_title(app: Application) {
    app.post("/todos")
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("todos", TODO_SEED_COUNT).await;
}

#[laravel::test]
async fn a_todo_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.delete(format!("/todos/{}", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_completed(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.post(format!("/todos/{}/completion", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    assert!(Todo::find_or_fail(todo.id).await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_completed_todo_can_be_reopened(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().completed().create().await?;

    app.delete(format!("/todos/{}/completion", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    assert!(Todo::find_or_fail(todo.id).await?.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_missing_todo_is_not_found(app: Application) {
    app.delete("/todos/999999").await.assert_not_found();
}

#[laravel::test]
async fn the_home_page_names_the_runtime(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("runtime", "Laravel Rust");
}
