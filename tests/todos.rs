use app::http::handlers::todos;
use app::models::Todo;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_shows_todos(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.get("/todos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("todos.0.title", todo.title.as_str());

    Ok(())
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

    app.assert_database_count("todos", 0).await;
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
