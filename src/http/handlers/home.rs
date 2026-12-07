use laravel::prelude::*;

use crate::http::handlers::projects;
use crate::models::Project;

pub async fn show() -> laravel::Result<Redirect> {
    let project = Project::query().order_by(Project::name).first().await?;

    Ok(match project {
        Some(project) => redirect!(projects::show, &project),
        None => redirect!(projects::create),
    })
}
