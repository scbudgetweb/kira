use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Issue;

#[model]
pub struct Attachment {
    pub id: u64,
    pub issue_id: u64,
    pub name: String,
    pub path: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub issue: BelongsTo<Issue>,
}

impl Attachment {
    pub fn folder(project_id: u64, issue_id: u64) -> String {
        format!("attachments/{project_id}/{issue_id}")
    }
}
