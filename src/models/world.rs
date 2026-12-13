use laravel::model::model;

/// The number of rows the worlds seed migration writes.
pub const WORLD_COUNT: u64 = 10_000;

#[model]
pub struct World {
    pub id: u64,
    #[serde(rename = "randomNumber")]
    pub random_number: i32,
}
