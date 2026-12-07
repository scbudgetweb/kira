use laravel::prelude::*;

use crate::http::handlers::projects::issues;
use crate::models::{Issue, Project};

pub async fn show(Params(key): Params<String>) -> laravel::Result<Redirect> {
    let (project_key, number) = key.rsplit_once('-').or_abort(404)?;
    let number: i32 = number.parse().ok().or_abort(404)?;

    let project = Project::query()
        .filter(Project::key.eq(project_key.to_uppercase()))
        .first_or_fail()
        .await?;

    let issue = project
        .issues()
        .filter(Issue::number.eq(number))
        .first_or_fail()
        .await?;

    Ok(redirect!(issues::show, &issue))
}
