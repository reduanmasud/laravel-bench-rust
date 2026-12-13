use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{TODO_PAGE_SIZE, Todo};

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::query]
pub struct TodoSearch {
    #[default]
    search: String,
}

pub async fn index(Query(params): Query<TodoSearch>) -> laravel::Result<Page> {
    let search = params.search.trim().to_owned();
    let todos = Todo::query()
        .when(!search.is_empty(), |query| {
            query.filter(Todo::title.like(format!("%{search}%")))
        })
        .order_by(Todo::id.desc())
        .limit(TODO_PAGE_SIZE)
        .get()
        .await?;

    Ok(inertia::render("Todos/Index", props! { search, todos }))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    create!(Todo { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;

    Ok(redirect!(index))
}
