use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::projects;
use crate::models::{Attachment, Comment, Issue, IssueType, Label, Priority, Project, Status};

#[laravel::input(fills = Issue)]
#[validate(anyone)]
pub struct IssueForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(20000))]
    pub description: Option<String>,
    pub issue_type: IssueType,
    pub priority: Priority,
    #[validate(required)]
    pub status_id: u64,
    pub parent_id: Option<u64>,
    pub due_on: Option<Date>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(20), each(max_length(50)))]
    pub labels: Vec<String>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct IssueFilters {
    pub issue_type: Option<IssueType>,
    pub status_id: Option<u64>,
    pub label_id: Option<u64>,
    #[default]
    #[validate(max_length(100))]
    pub q: String,
}

pub async fn index(project: Project, Query(filters): Query<IssueFilters>) -> laravel::Result<Page> {
    let mut query = project.issues().with((
        Issue::status,
        Issue::parent,
        Issue::labels.query(|labels| labels.order_by(Label::name)),
    ));

    if let Some(issue_type) = filters.issue_type {
        query = query.filter(Issue::issue_type.eq(issue_type));
    }

    if let Some(status_id) = filters.status_id {
        query = query.filter(Issue::status_id.eq(status_id));
    }

    if let Some(label_id) = filters.label_id {
        query = query.has_where(Issue::labels, Label::id.eq(label_id));
    }

    if !filters.q.is_empty() {
        query = query.filter(Issue::title.contains(&filters.q));
    }

    let issues = query.order_by(Issue::number.desc()).get().await?;
    let statuses = statuses_of(&project).await?;
    let labels = labels_of(&project).await?;

    Ok(inertia::render(
        "Issues/Index",
        props! { project, issues, statuses, labels, filters },
    ))
}

pub async fn create(project: Project) -> laravel::Result<Page> {
    let statuses = statuses_of(&project).await?;
    let epics = epics_of(&project, None).await?;
    let labels = labels_of(&project).await?;

    Ok(inertia::render(
        "Issues/Create",
        props! { project, statuses, epics, labels },
    ))
}

pub async fn store(mut project: Project, Valid(form): Valid<IssueForm>) -> laravel::Result<Redirect> {
    let issue = insert(&mut project, form).await?;

    inertia::flash("success", format!("{}-{} created.", project.key, issue.number))?;

    Ok(redirect!(show, &issue))
}

pub async fn show(mut issue: Issue) -> laravel::Result<Page> {
    issue
        .load((
            Issue::project,
            Issue::status,
            Issue::parent,
            Issue::children
                .query(|children| children.order_by(Issue::number))
                .with(Issue::status),
            Issue::labels.query(|labels| labels.order_by(Label::name)),
            Issue::comments.query(|comments| comments.order_by(Comment::id)),
            Issue::attachments.query(|attachments| attachments.order_by(Attachment::id)),
        ))
        .await?;

    Ok(inertia::render("Issues/Show", props! { issue }))
}

pub async fn edit(mut issue: Issue) -> laravel::Result<Page> {
    issue.load((Issue::project, Issue::labels)).await?;

    let statuses = statuses_of(&issue.project).await?;
    let epics = epics_of(&issue.project, Some(issue.id)).await?;
    let labels = labels_of(&issue.project).await?;

    Ok(inertia::render(
        "Issues/Edit",
        props! { issue, statuses, epics, labels },
    ))
}

pub async fn update(mut issue: Issue, Valid(form): Valid<IssueForm>) -> laravel::Result<Redirect> {
    save(&mut issue, form).await?;

    inertia::flash("success", "Issue saved.")?;

    Ok(redirect!(show, &issue))
}

pub async fn destroy(issue: Issue) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(issue.project_id).await?;
    let files = Attachment::folder(project.id, issue.id);

    issue.delete().await?;
    storage::disk("public")?.delete_directory(&files).await?;

    inertia::flash("success", "Issue deleted.")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn insert(project: &mut Project, mut form: IssueForm) -> laravel::Result<Issue> {
    check(project.id, &form, None).await?;
    let labels = std::mem::take(&mut form.labels);

    db::transaction(async |_| {
        let number = Issue::next_number(project).await?;
        let position = Issue::next_position(form.status_id).await?;

        let issue = create!(Issue {
            project: &*project,
            number,
            position,
            ..form
        })
        .await?;
        sync_labels(&issue, &labels).await?;

        Ok(issue)
    })
    .await
}

pub async fn save(issue: &mut Issue, mut form: IssueForm) -> laravel::Result<()> {
    check(issue.project_id, &form, Some(issue.id)).await?;
    let labels = std::mem::take(&mut form.labels);

    let position = if form.status_id == issue.status_id {
        issue.position
    } else {
        Issue::next_position(form.status_id).await?
    };

    db::transaction(async |_| {
        update!(issue { position, ..form }).await?;
        sync_labels(issue, &labels).await
    })
    .await
}

/// Links the issue to exactly these label names, creating any the project doesn't have yet.
async fn sync_labels(issue: &Issue, names: &[String]) -> laravel::Result<()> {
    let mut ids = Vec::new();

    for name in names.iter().map(|name| name.trim()).filter(|name| !name.is_empty()) {
        let label = Label::first_or_create(
            Label::project_id.eq(issue.project_id) & Label::name.eq(name),
            create!(Label { .. }),
        )
        .await?;
        ids.push(label.id);
    }

    ids.sort_unstable();
    ids.dedup();
    issue.labels().sync(&ids).await?;

    Ok(())
}

async fn check(project_id: u64, form: &IssueForm, issue_id: Option<u64>) -> laravel::Result<()> {
    let status_in_project = Status::query()
        .filter(Status::id.eq(form.status_id) & Status::project_id.eq(project_id))
        .exists()
        .await?;

    if !status_in_project {
        invalid!(status_id => "Pick a status from this project.");
    }

    let Some(parent_id) = form.parent_id else {
        return Ok(());
    };

    if form.issue_type == IssueType::Epic {
        invalid!(parent_id => "An epic can't belong to another epic.");
    }

    let parent_is_epic = Issue::query()
        .filter(Issue::id.eq(parent_id) & Issue::project_id.eq(project_id))
        .filter(Issue::issue_type.eq(IssueType::Epic))
        .exists()
        .await?;

    if !parent_is_epic || issue_id == Some(parent_id) {
        invalid!(parent_id => "Pick an epic from this project.");
    }

    Ok(())
}

async fn statuses_of(project: &Project) -> laravel::Result<Vec<Status>> {
    project
        .statuses()
        .order_by(Status::position)
        .order_by(Status::id)
        .get()
        .await
}

pub async fn labels_of(project: &Project) -> laravel::Result<Vec<Label>> {
    project.labels().order_by(Label::name).get().await
}

async fn epics_of(project: &Project, except: Option<u64>) -> laravel::Result<Vec<Issue>> {
    let mut query = project.issues().filter(Issue::issue_type.eq(IssueType::Epic));

    if let Some(id) = except {
        query = query.filter(Issue::id.ne(id));
    }

    query.order_by(Issue::number).get().await
}
