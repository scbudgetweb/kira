use laravel::prelude::*;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::handlers::projects::{self, NewProject};
use crate::models::{Project, Status};

pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "list_projects",
            "description": "List all projects with their key, description and statuses (in board order).",
            "inputSchema": { "type": "object", "properties": {} },
        }),
        json!({
            "name": "create_project",
            "description": "Create a project. It gets the statuses New, In Progress and Complete.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "key": { "type": "string", "description": "Up to 10 letters, used in issue keys (e.g. KIRA)." },
                    "description": { "type": "string" },
                },
                "required": ["name", "key"],
            },
        }),
    ]
}

#[derive(Deserialize)]
pub struct CreateArgs {
    name: String,
    key: String,
    description: Option<String>,
}

pub async fn list() -> laravel::Result<Value> {
    let projects = Project::query()
        .with(Project::statuses.query(|statuses| statuses.order_by(Status::position).order_by(Status::id)))
        .order_by(Project::name)
        .get()
        .await?;

    Ok(projects.iter().map(project_json).collect())
}

pub async fn create(args: CreateArgs) -> laravel::Result<Value> {
    let form = NewProject {
        name: args.name,
        key: args.key.trim().to_uppercase(),
        description: args.description,
    };
    form.validate().await?;

    let mut project = projects::insert(form).await?;
    project
        .load(Project::statuses.query(|statuses| statuses.order_by(Status::position)))
        .await?;

    Ok(project_json(&project))
}

fn project_json(project: &Project) -> Value {
    let statuses: Vec<Value> = project
        .statuses
        .iter()
        .map(|status| json!({ "name": status.name, "is_done": status.is_done }))
        .collect();

    json!({
        "key": project.key,
        "name": project.name,
        "description": project.description,
        "statuses": statuses,
        "url": route!(projects::show, project).ok(),
    })
}
