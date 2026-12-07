use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Issue, Status};

#[laravel::input]
#[validate(anyone)]
pub struct IssuePosition {
    #[validate(required)]
    pub status_id: u64,
    #[validate(required, min_value(0))]
    pub position: i32,
}

pub async fn update(mut issue: Issue, Valid(form): Valid<IssuePosition>) -> laravel::Result<Redirect> {
    let status = Status::query()
        .filter(Status::id.eq(form.status_id) & Status::project_id.eq(issue.project_id))
        .first()
        .await?;

    let Some(status) = status else {
        invalid!(status_id => "Pick a status from this project.");
    };

    issue.move_to(&status, form.position).await?;

    Ok(Redirect::back())
}
