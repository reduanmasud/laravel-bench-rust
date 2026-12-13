use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{completed_todos, home, todos};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.delete("/todos/{todo}", todos::destroy);
    route.post("/todos/{todo}/completion", completed_todos::store);
    route.delete("/todos/{todo}/completion", completed_todos::destroy);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
