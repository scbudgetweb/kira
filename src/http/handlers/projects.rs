pub mod issues;
pub mod labels;
pub mod pages;
pub mod statuses;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;

use crate::models::{Issue, Label, Project, Status};

#[laravel::input(fills = Project)]
#[validate(anyone)]
pub struct NewProject {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(required, alpha, max_length(10), unique(Project::key))]
    pub key: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

#[laravel::input(fills = Project)]
#[validate(anyone)]
pub struct EditProject {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(required, alpha, max_length(10), unique(Project::key, ignore = route("project")))]
    pub key: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let projects = Project::query()
        .with_count((Project::issues, Project::statuses))
        .order_by(Project::name)
        .get()
        .await?;

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn create() -> Page {
    inertia::render("Projects/Create", ())
}

pub async fn store(Valid(form): Valid<NewProject>) -> laravel::Result<Redirect> {
    let project = insert(form).await?;

    inertia::flash("success", "Project created.")?;

    Ok(redirect!(show, &project))
}

pub async fn insert(form: NewProject) -> laravel::Result<Project> {
    db::transaction(async |_| {
        let project = create!(Project { ..form }).await?;
        project.create_default_statuses().await?;

        Ok(project)
    })
    .await
}

pub async fn show(mut project: Project) -> laravel::Result<Page> {
    project
        .load(
            Project::statuses
                .query(|statuses| statuses.order_by(Status::position).order_by(Status::id))
                .with(
                    Status::issues
                        .query(|issues| issues.order_by(Issue::position).order_by(Issue::id))
                        .with((
                            Issue::parent,
                            Issue::labels.query(|labels| labels.order_by(Label::name)),
                        )),
                ),
        )
        .await?;

    Ok(inertia::render("Projects/Board", props! { project }))
}

pub async fn edit(mut project: Project) -> laravel::Result<Page> {
    project
        .load(Project::statuses.query(|statuses| statuses.order_by(Status::position).order_by(Status::id)))
        .await?;
    project.statuses.load_count(Status::issues).await?;
    let labels = project
        .labels()
        .with_count(Label::issues)
        .order_by(Label::name)
        .get()
        .await?;

    Ok(inertia::render("Projects/Edit", props! { project, labels }))
}

pub async fn update(mut project: Project, Valid(form): Valid<EditProject>) -> laravel::Result<Redirect> {
    update!(project { ..form }).await?;

    inertia::flash("success", "Project saved.")?;

    Ok(redirect!(edit, &project))
}

pub async fn destroy(project: Project) -> laravel::Result<Redirect> {
    let images = format!("docs/{}", project.id);
    let attachments = format!("attachments/{}", project.id);

    project.delete().await?;
    let disk = storage::disk("public")?;
    disk.delete_directory(&images).await?;
    disk.delete_directory(&attachments).await?;

    inertia::flash("success", "Project deleted.")?;

    Ok(redirect!(index))
}
