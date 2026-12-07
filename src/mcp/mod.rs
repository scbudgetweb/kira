mod issues;
mod pages;
mod projects;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::models::Project;

pub const INSTRUCTIONS: &str = "Kira is the user's local project tracker (a small Jira alternative). \
Projects have a short key (e.g. KIRA) and issues are referred to by keys like KIRA-12. \
Issue types are epic, story, task and bug; stories, tasks and bugs may belong to an epic. \
Issues can have labels, a due date (YYYY-MM-DD), comments and attachments. \
Each project has its own ordered statuses; the last one is usually the done status. \
Each project also has Docs: a tree of Markdown pages. \
When the user asks you to track work: create an epic for the plan or feature, a story per step under it, \
move each to In Progress while you work on it and to the done status when it's finished. \
Start with list_projects to see the projects and their statuses.";

pub fn tools() -> Vec<Value> {
    [projects::tools(), issues::tools(), pages::tools()].concat()
}

pub async fn call(name: &str, arguments: Value) -> laravel::Result<Value> {
    match name {
        "list_projects" => projects::list().await,
        "create_project" => projects::create(parse(arguments)?).await,
        "list_issues" => issues::list(parse(arguments)?).await,
        "get_issue" => issues::get(parse(arguments)?).await,
        "create_issue" => issues::create(parse(arguments)?).await,
        "update_issue" => issues::update(parse(arguments)?).await,
        "add_comment" => issues::comment(parse(arguments)?).await,
        "list_pages" => pages::list(parse(arguments)?).await,
        "get_page" => pages::get(parse(arguments)?).await,
        "create_page" => pages::create(parse(arguments)?).await,
        "update_page" => pages::update(parse(arguments)?).await,
        _ => Err(laravel::Error::msg(format!("Unknown tool {name}."))),
    }
}

fn parse<T: DeserializeOwned>(arguments: Value) -> laravel::Result<T> {
    serde_json::from_value(arguments).map_err(|error| laravel::Error::msg(format!("Invalid arguments: {error}")))
}

async fn project_by_key(key: &str) -> laravel::Result<Project> {
    Project::query()
        .filter(Project::key.eq(key.trim().to_uppercase()))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("There's no project with the key {key}. Use list_projects.")))
}
