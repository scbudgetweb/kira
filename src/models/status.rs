use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Issue, Project};

#[model]
pub struct Status {
    pub id: u64,
    pub project_id: u64,
    pub name: String,
    #[default]
    pub position: i32,
    #[default]
    pub is_done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub issues: HasMany<Issue>,
}

#[factory(Status)]
pub struct StatusFactory;

impl StatusFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Status> {
        create!(Status {
            project: Project::factory(),
            name: fake.word(),
        })
    }
}
