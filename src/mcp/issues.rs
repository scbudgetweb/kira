use laravel::prelude::*;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use laravel::model::create;
use laravel::time::civil::Date;

use super::project_by_key;
use crate::http::handlers::issues::attachments;
use crate::http::handlers::issues::comments::CommentForm;
use crate::http::handlers::projects::issues::{self, IssueForm};
use crate::models::{Attachment, Comment, Issue, IssueType, Label, Priority, Project, Status};

pub fn tools() -> Vec<Value> {
    let issue_type = json!({ "type": "string", "enum": ["epic", "story", "task", "bug"] });
    let priority = json!({ "type": "string", "enum": ["lowest", "low", "medium", "high", "highest"] });
    let status = json!({ "type": "string", "description": "A status name from list_projects, e.g. \"In Progress\"." });
    let parent = json!({ "type": "string", "description": "Key of an epic in the same project, e.g. KIRA-1." });
    let labels = json!({
        "type": "array",
        "items": { "type": "string" },
        "description": "Label names. New names are created in the project.",
    });
    let due_on = json!({ "type": "string", "description": "Due date as YYYY-MM-DD." });

    vec![
        json!({
            "name": "list_issues",
            "description": "List a project's issues, newest first. Filter by status name, type or a title search.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, e.g. KIRA." },
                    "status": status,
                    "issue_type": issue_type,
                    "label": { "type": "string", "description": "A label name." },
                    "query": { "type": "string", "description": "Text the title contains." },
                },
                "required": ["project"],
            },
        }),
        json!({
            "name": "get_issue",
            "description": "Get one issue by key (e.g. KIRA-12), with its description and, for an epic, its child issues.",
            "inputSchema": {
                "type": "object",
                "properties": { "key": { "type": "string" } },
                "required": ["key"],
            },
        }),
        json!({
            "name": "create_issue",
            "description": "Create an issue. Defaults: type task, priority medium, the project's first status.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, e.g. KIRA." },
                    "title": { "type": "string" },
                    "description": { "type": "string", "description": "Markdown." },
                    "issue_type": issue_type,
                    "priority": priority,
                    "status": status,
                    "parent": parent,
                    "labels": labels,
                    "due_on": due_on,
                },
                "required": ["project", "title"],
            },
        }),
        json!({
            "name": "update_issue",
            "description": "Update an issue. Only the fields you pass change. Pass status to move it on the board, parent \"\" to remove it from its epic, labels to replace all its labels, and due_on \"\" to clear the due date.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "key": { "type": "string" },
                    "title": { "type": "string" },
                    "description": { "type": "string", "description": "Markdown. Replaces the whole description." },
                    "issue_type": issue_type,
                    "priority": priority,
                    "status": status,
                    "parent": parent,
                    "labels": labels,
                    "due_on": due_on,
                },
                "required": ["key"],
            },
        }),
        json!({
            "name": "add_comment",
            "description": "Add a Markdown comment to an issue, e.g. a progress note or a decision.",
            "inputSchema": {
                "type": "object",
                "properties": { "key": { "type": "string" }, "body": { "type": "string" } },
                "required": ["key", "body"],
            },
        }),
    ]
}

#[derive(Deserialize)]
pub struct ListArgs {
    project: String,
    status: Option<String>,
    issue_type: Option<IssueType>,
    label: Option<String>,
    query: Option<String>,
}

#[derive(Deserialize)]
pub struct CommentArgs {
    key: String,
    body: String,
}

#[derive(Deserialize)]
pub struct KeyArgs {
    key: String,
}

#[derive(Deserialize)]
pub struct CreateArgs {
    project: String,
    title: String,
    description: Option<String>,
    issue_type: Option<IssueType>,
    priority: Option<Priority>,
    status: Option<String>,
    parent: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    due_on: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateArgs {
    key: String,
    title: Option<String>,
    description: Option<String>,
    issue_type: Option<IssueType>,
    priority: Option<Priority>,
    status: Option<String>,
    parent: Option<String>,
    labels: Option<Vec<String>>,
    due_on: Option<String>,
}

pub async fn list(args: ListArgs) -> laravel::Result<Value> {
    let project = project_by_key(&args.project).await?;
    let statuses = statuses_of(&project).await?;
    let mut query = project.issues().with((
        Issue::parent,
        Issue::labels.query(|labels| labels.order_by(Label::name)),
    ));

    if let Some(name) = &args.status {
        query = query.filter(Issue::status_id.eq(status_named(&statuses, name)?.id));
    }

    if let Some(issue_type) = args.issue_type {
        query = query.filter(Issue::issue_type.eq(issue_type));
    }

    if let Some(name) = &args.label {
        query = query.has_where(Issue::labels, Label::name.eq(name.trim()));
    }

    if let Some(text) = args.query.as_deref().filter(|text| !text.is_empty()) {
        query = query.filter(Issue::title.contains(text));
    }

    let issues = query.order_by(Issue::number.desc()).get().await?;

    Ok(issues
        .iter()
        .map(|issue| {
            let mut json = summary(&project, &statuses, issue);
            json["labels"] = json!(label_names(issue));
            json
        })
        .collect())
}

pub async fn get(args: KeyArgs) -> laravel::Result<Value> {
    let (project, mut issue) = issue_by_key(&args.key).await?;
    issue
        .load((
            Issue::parent,
            Issue::children
                .query(|children| children.order_by(Issue::number))
                .with(Issue::parent),
            Issue::labels.query(|labels| labels.order_by(Label::name)),
            Issue::comments.query(|comments| comments.order_by(Comment::id)),
            Issue::attachments.query(|attachments| attachments.order_by(Attachment::id)),
        ))
        .await?;

    let statuses = statuses_of(&project).await?;
    let children: Vec<Value> = issue
        .children
        .iter()
        .map(|child| summary(&project, &statuses, child))
        .collect();

    let mut json = summary(&project, &statuses, &issue);
    let comments: Vec<Value> = issue
        .comments
        .iter()
        .map(|comment| json!({ "id": comment.id, "body": comment.body, "created_at": comment.created_at }))
        .collect();
    let attachments: Vec<Value> = issue
        .attachments
        .iter()
        .map(|file| json!({ "name": file.name, "size": file.size, "url": route!(attachments::show, file).ok() }))
        .collect();

    json["labels"] = json!(label_names(&issue));
    json["description"] = json!(issue.description);
    json["children"] = json!(children);
    json["comments"] = json!(comments);
    json["attachments"] = json!(attachments);
    json["url"] = json!(route!(issues::show, &issue).ok());

    Ok(json)
}

pub async fn create(args: CreateArgs) -> laravel::Result<Value> {
    let mut project = project_by_key(&args.project).await?;
    let statuses = statuses_of(&project).await?;

    let status_id = match &args.status {
        Some(name) => status_named(&statuses, name)?.id,
        None => project.first_status().await?.id,
    };

    let form = IssueForm {
        title: args.title,
        description: args.description,
        issue_type: args.issue_type.unwrap_or(IssueType::Task),
        priority: args.priority.unwrap_or(Priority::Medium),
        status_id,
        parent_id: parent_id(&project, args.parent.as_deref()).await?,
        due_on: parse_date(args.due_on.as_deref())?,
        labels: args.labels,
    };
    form.validate().await?;

    let issue = issues::insert(&mut project, form).await?;

    get(KeyArgs {
        key: key_of(&project, &issue),
    })
    .await
}

pub async fn update(args: UpdateArgs) -> laravel::Result<Value> {
    let (project, mut issue) = issue_by_key(&args.key).await?;
    let statuses = statuses_of(&project).await?;

    let status_id = match &args.status {
        Some(name) => status_named(&statuses, name)?.id,
        None => issue.status_id,
    };

    let parent_id = match args.parent.as_deref() {
        Some(key) => parent_id(&project, Some(key)).await?,
        None => issue.parent_id,
    };

    let labels = match args.labels {
        Some(labels) => labels,
        None => {
            issue.load(Issue::labels).await?;
            label_names(&issue)
        }
    };

    let due_on = match args.due_on.as_deref() {
        Some(text) => parse_date(Some(text))?,
        None => issue.due_on,
    };

    let form = IssueForm {
        title: args.title.unwrap_or_else(|| issue.title.clone()),
        description: args.description.or_else(|| issue.description.clone()),
        issue_type: args.issue_type.unwrap_or(issue.issue_type),
        priority: args.priority.unwrap_or(issue.priority),
        status_id,
        parent_id,
        due_on,
        labels,
    };
    form.validate().await?;

    issues::save(&mut issue, form).await?;

    get(KeyArgs { key: args.key }).await
}

pub async fn comment(args: CommentArgs) -> laravel::Result<Value> {
    let (_, issue) = issue_by_key(&args.key).await?;
    let form = CommentForm { body: args.body };
    form.validate().await?;

    create!(Comment { issue: &issue, ..form }).await?;

    get(KeyArgs { key: args.key }).await
}

fn parse_date(text: Option<&str>) -> laravel::Result<Option<Date>> {
    match text.map(str::trim).filter(|text| !text.is_empty()) {
        Some(text) => text
            .parse()
            .map(Some)
            .map_err(|_| laravel::Error::msg(format!("{text} isn't a date. Use YYYY-MM-DD."))),
        None => Ok(None),
    }
}

fn label_names(issue: &Issue) -> Vec<String> {
    issue.labels.iter().map(|label| label.name.clone()).collect()
}

async fn issue_by_key(key: &str) -> laravel::Result<(Project, Issue)> {
    let not_found = || laravel::Error::msg(format!("There's no issue {key}. Issue keys look like KIRA-12."));

    let (project_key, number) = key.trim().rsplit_once('-').ok_or_else(not_found)?;
    let number: i32 = number.parse().map_err(|_| not_found())?;
    let project = project_by_key(project_key).await?;

    let issue = project
        .issues()
        .filter(Issue::number.eq(number))
        .first()
        .await?
        .ok_or_else(not_found)?;

    Ok((project, issue))
}

async fn parent_id(project: &Project, key: Option<&str>) -> laravel::Result<Option<u64>> {
    let Some(key) = key.filter(|key| !key.trim().is_empty()) else {
        return Ok(None);
    };

    let (parent_project, parent) = issue_by_key(key).await?;

    if parent_project.id != project.id {
        return Err(laravel::Error::msg(format!(
            "{key} isn't in the {} project.",
            project.key
        )));
    }

    Ok(Some(parent.id))
}

async fn statuses_of(project: &Project) -> laravel::Result<Vec<Status>> {
    project
        .statuses()
        .order_by(Status::position)
        .order_by(Status::id)
        .get()
        .await
}

fn status_named<'a>(statuses: &'a [Status], name: &str) -> laravel::Result<&'a Status> {
    statuses
        .iter()
        .find(|status| status.name.eq_ignore_ascii_case(name.trim()))
        .ok_or_else(|| {
            let names: Vec<&str> = statuses.iter().map(|status| status.name.as_str()).collect();
            laravel::Error::msg(format!("There's no status {name}. Pick one of: {}.", names.join(", ")))
        })
}

fn key_of(project: &Project, issue: &Issue) -> String {
    format!("{}-{}", project.key, issue.number)
}

fn summary(project: &Project, statuses: &[Status], issue: &Issue) -> Value {
    let status = statuses.iter().find(|status| status.id == issue.status_id);
    let parent = issue.parent.as_ref().map(|parent| key_of(project, parent));

    json!({
        "key": key_of(project, issue),
        "issue_type": issue.issue_type,
        "title": issue.title,
        "status": status.map(|status| &status.name),
        "is_done": status.is_some_and(|status| status.is_done),
        "priority": issue.priority,
        "due_on": issue.due_on,
        "parent": parent,
    })
}
