use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::todos;
use crate::models::Todo;

pub async fn store(mut todo: Todo) -> laravel::Result<Redirect> {
    update!(todo {
        completed_at: laravel::now()
    })
    .await?;

    Ok(redirect!(todos::index))
}

pub async fn destroy(mut todo: Todo) -> laravel::Result<Redirect> {
    update!(todo {
        completed_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(todos::index))
}
