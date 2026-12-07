use laravel::db;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Attachment, Comment, Label, Project, Status};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IssueType {
    Epic,
    Story,
    Task,
    Bug,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Lowest,
    Low,
    Medium,
    High,
    Highest,
}

#[model]
pub struct Issue {
    pub id: u64,
    pub project_id: u64,
    pub status_id: u64,
    pub parent_id: Option<u64>,
    pub number: i32,
    pub issue_type: IssueType,
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    #[default]
    pub position: i32,
    pub due_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to]
    pub status: BelongsTo<Status>,
    #[belongs_to]
    pub parent: BelongsTo<Option<Issue>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Issue>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub attachments: HasMany<Attachment>,
    #[belongs_to_many]
    pub labels: BelongsToMany<Label>,
}

impl Issue {
    pub async fn next_number(project: &mut Project) -> laravel::Result<i32> {
        let number = project.next_number;

        update!(project { next_number += 1 }).await?;

        Ok(number)
    }

    pub async fn next_position(status_id: u64) -> laravel::Result<i32> {
        let last = Issue::query()
            .filter(Issue::status_id.eq(status_id))
            .max(Issue::position)
            .await?;

        Ok(last.map_or(0, |position: i32| position + 1))
    }

    pub async fn move_to(&mut self, status: &Status, position: i32) -> laravel::Result<()> {
        let status_id = status.id;
        let id = self.id;

        db::transaction(async |_| {
            let mut siblings = Issue::query()
                .filter(Issue::status_id.eq(status_id) & Issue::id.ne(id))
                .order_by(Issue::position)
                .order_by(Issue::id)
                .pluck(Issue::id)
                .await?;

            let index = usize::try_from(position.max(0)).unwrap_or(0).min(siblings.len());
            siblings.insert(index, id);

            for (position, sibling) in (0..).zip(siblings) {
                update!(Issue::query().filter(Issue::id.eq(sibling)) { position, status_id }).await?;
            }

            Ok(())
        })
        .await?;

        self.status_id = status_id;
        self.position = position;

        Ok(())
    }
}

#[factory(Issue)]
pub struct IssueFactory;

impl IssueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Issue> {
        create!(Issue {
            project: Project::factory(),
            status: Status::factory(),
            number: fake.unique().number(1..=1_000_000),
            issue_type: IssueType::Task,
            title: fake.sentence(),
            priority: Priority::Medium,
        })
    }
}
