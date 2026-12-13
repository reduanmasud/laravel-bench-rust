use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Todo;

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

pub async fn index() -> laravel::Result<Page> {
    let todos = Todo::query()
        .order_by(Todo::created_at.desc())
        .order_by(Todo::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Todos/Index", props! { todos }))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    create!(Todo { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;

    Ok(redirect!(index))
}
