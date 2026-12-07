use laravel::prelude::*;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::project_by_key;
use crate::http::handlers::projects::pages::{self, PageForm};
use crate::models::{Page, Project};

pub fn tools() -> Vec<Value> {
    let parent_id =
        json!({ "type": "integer", "description": "Id of the parent page. Leave out for a top-level page." });

    vec![
        json!({
            "name": "list_pages",
            "description": "List a project's docs pages (id, parent_id, title) in tree order. Use get_page to read one.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string", "description": "Project key, e.g. KIRA." } },
                "required": ["project"],
            },
        }),
        json!({
            "name": "get_page",
            "description": "Get a docs page, including its Markdown body.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"],
            },
        }),
        json!({
            "name": "create_page",
            "description": "Create a docs page. The body is GitHub-flavoured Markdown; issue keys like KIRA-12 become links.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string", "description": "Project key, e.g. KIRA." },
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                    "parent_id": parent_id,
                },
                "required": ["project", "title"],
            },
        }),
        json!({
            "name": "update_page",
            "description": "Update a docs page. Only the fields you pass change; body replaces the whole page. Pass parent_id 0 to move it to the top level.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer" },
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                    "parent_id": parent_id,
                },
                "required": ["id"],
            },
        }),
    ]
}

#[derive(Deserialize)]
pub struct ProjectArgs {
    project: String,
}

#[derive(Deserialize)]
pub struct IdArgs {
    id: u64,
}

#[derive(Deserialize)]
pub struct CreateArgs {
    project: String,
    title: String,
    #[serde(default)]
    body: String,
    parent_id: Option<u64>,
}

#[derive(Deserialize)]
pub struct UpdateArgs {
    id: u64,
    title: Option<String>,
    body: Option<String>,
    parent_id: Option<u64>,
}

pub async fn list(args: ProjectArgs) -> laravel::Result<Value> {
    let project = project_by_key(&args.project).await?;
    let pages = Page::tree_of(project.id).await?;

    Ok(pages
        .iter()
        .map(|page| json!({ "id": page.id, "parent_id": page.parent_id, "title": page.title }))
        .collect())
}

pub async fn get(args: IdArgs) -> laravel::Result<Value> {
    let page = page_by_id(args.id).await?;
    let project = Project::find_or_fail(page.project_id).await?;

    Ok(json!({
        "id": page.id,
        "project": project.key,
        "parent_id": page.parent_id,
        "title": page.title,
        "body": page.body,
        "url": route!(pages::show, &page).ok(),
    }))
}

pub async fn create(args: CreateArgs) -> laravel::Result<Value> {
    let project = project_by_key(&args.project).await?;
    let form = PageForm {
        title: args.title,
        body: args.body,
        parent_id: args.parent_id,
    };
    form.validate().await?;

    let page = pages::insert(&project, form).await?;

    get(IdArgs { id: page.id }).await
}

pub async fn update(args: UpdateArgs) -> laravel::Result<Value> {
    let mut page = page_by_id(args.id).await?;
    let form = PageForm {
        title: args.title.unwrap_or_else(|| page.title.clone()),
        body: args.body.unwrap_or_else(|| page.body.clone()),
        parent_id: match args.parent_id {
            Some(0) => None,
            Some(id) => Some(id),
            None => page.parent_id,
        },
    };
    form.validate().await?;

    pages::save(&mut page, form).await?;

    get(IdArgs { id: page.id }).await
}

async fn page_by_id(id: u64) -> laravel::Result<Page> {
    Page::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("There's no page with id {id}. Use list_pages.")))
}
