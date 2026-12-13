use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// How many todos every runtime seeds, so search has rows to look through.
pub const TODO_SEED_COUNT: u64 = 10_000;

/// The most todos the list shows: the newest ones, or the newest that match a search.
pub const TODO_PAGE_SIZE: u64 = 50;

#[model]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Todo)]
pub struct TodoFactory;

impl TodoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Todo> {
        create!(Todo {
            title: fake.sentence(),
            completed_at: None::<Timestamp>,
        })
    }

    pub fn completed(self) -> Self {
        self.state(|todo, _| todo.completed_at(laravel::now()))
    }
}
