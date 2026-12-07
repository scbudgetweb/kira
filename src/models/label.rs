use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Issue, Project};

#[model]
pub struct Label {
    pub id: u64,
    pub project_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to_many]
    pub issues: BelongsToMany<Issue>,
}
