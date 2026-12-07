use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Issue, Label, Page, Status};

const DEFAULT_STATUSES: [(&str, bool); 3] = [("New", false), ("In Progress", false), ("Complete", true)];

#[model]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub key: String,
    pub description: Option<String>,
    #[default]
    pub next_number: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub statuses: HasMany<Status>,
    #[has_many]
    pub issues: HasMany<Issue>,
    #[has_many]
    pub pages: HasMany<Page>,
    #[has_many]
    pub labels: HasMany<Label>,
}

impl Project {
    pub async fn create_default_statuses(&self) -> laravel::Result<()> {
        for (position, (name, is_done)) in (0..).zip(DEFAULT_STATUSES) {
            create!(self.statuses() { name, position, is_done }).await?;
        }

        Ok(())
    }

    pub async fn first_status(&self) -> laravel::Result<Status> {
        self.statuses()
            .order_by(Status::position)
            .order_by(Status::id)
            .first_or_fail()
            .await
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            name: fake.words(2),
            key: fake.unique().alphanumeric(6).to_uppercase(),
        })
    }

    pub fn with_default_statuses(self) -> Self {
        self.after_creating(|project| async move { project.create_default_statuses().await })
    }
}
