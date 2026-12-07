use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Project, Status};

#[laravel::input(fills = Status)]
#[validate(anyone)]
pub struct StatusForm {
    #[validate(required, max_length(50))]
    pub name: String,
    #[serde(default)]
    pub is_done: bool,
}

pub async fn store(project: Project, Valid(form): Valid<StatusForm>) -> laravel::Result<Redirect> {
    let last = project.statuses().max(Status::position).await?;
    let position = last.map_or(0, |position: i32| position + 1);

    create!(project.statuses() { position, ..form }).await?;

    Ok(Redirect::back())
}

pub async fn update(mut status: Status, Valid(form): Valid<StatusForm>) -> laravel::Result<Redirect> {
    update!(status { ..form }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(status: Status) -> laravel::Result<Redirect> {
    if status.issues().exists().await? {
        invalid!(status => "Move this status's issues elsewhere before deleting it.");
    }

    let siblings = Status::query()
        .filter(Status::project_id.eq(status.project_id))
        .count()
        .await?;

    if siblings <= 1 {
        invalid!(status => "A project needs at least one status.");
    }

    status.delete().await?;

    inertia::flash("success", "Status deleted.")?;

    Ok(Redirect::back())
}
