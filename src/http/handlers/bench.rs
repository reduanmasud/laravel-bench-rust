use laravel::prelude::*;
use serde_json::json;

use crate::models::{WORLD_COUNT, World};

#[laravel::query]
pub struct QueryCount {
    #[default = 1]
    queries: i64,
}

pub async fn plaintext() -> &'static str {
    "Hello, World!"
}

pub async fn json() -> Json<serde_json::Value> {
    Json(json!({ "message": "Hello, World!" }))
}

pub async fn db() -> laravel::Result<Json<World>> {
    Ok(Json(random_world().await?))
}

pub async fn queries(Query(params): Query<QueryCount>) -> laravel::Result<Json<Vec<World>>> {
    let count = params.queries.clamp(1, 500) as usize;
    let mut worlds = Vec::with_capacity(count);
    for _ in 0..count {
        worlds.push(random_world().await?);
    }

    Ok(Json(worlds))
}

pub async fn worlds() -> laravel::Result<Json<Vec<World>>> {
    let worlds = World::query().order_by(World::id).limit(100).get().await?;

    Ok(Json(worlds))
}

async fn random_world() -> laravel::Result<World> {
    World::find_or_fail(fastrand::u64(1..=WORLD_COUNT)).await
}
