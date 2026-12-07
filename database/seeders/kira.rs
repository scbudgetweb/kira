use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::{create, update};
use serde::Deserialize;

use laravel::time::civil::Date;

use crate::models::{Comment, Issue, IssueType, Label, Page, Priority, Project};

/// Kira's own project (issues and docs), so a fresh install has something to explore. The snapshot
/// is exported from a running Kira through its MCP endpoint.
const SNAPSHOT: &str = include_str!("kira.json");

#[derive(Deserialize)]
struct Snapshot {
    project: ProjectRow,
    statuses: Vec<StatusRow>,
    issues: Vec<IssueRow>,
    pages: Vec<PageRow>,
}

#[derive(Deserialize)]
struct ProjectRow {
    name: String,
    key: String,
    description: Option<String>,
}

#[derive(Deserialize)]
struct StatusRow {
    name: String,
    is_done: bool,
}

#[derive(Deserialize)]
struct IssueRow {
    number: i32,
    issue_type: IssueType,
    title: String,
    description: Option<String>,
    priority: Priority,
    status: String,
    parent: Option<i32>,
    #[serde(default)]
    due_on: Option<Date>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    comments: Vec<String>,
}

#[derive(Deserialize)]
struct PageRow {
    id: u64,
    parent_id: Option<u64>,
    title: String,
    body: String,
}

#[seeder]
pub async fn kira() -> laravel::Result<()> {
    let snapshot: Snapshot = serde_json::from_str(SNAPSHOT)?;

    if Project::query()
        .filter(Project::key.eq(&snapshot.project.key))
        .exists()
        .await?
    {
        return Ok(());
    }

    let next_number = snapshot.issues.iter().map(|issue| issue.number).max().unwrap_or(0) + 1;
    let project = create!(Project {
        name: snapshot.project.name,
        key: snapshot.project.key,
        description: snapshot.project.description,
        next_number,
    })
    .await?;

    let mut statuses = HashMap::new();
    for (position, row) in (0..).zip(snapshot.statuses) {
        let status = create!(project.statuses() { name: row.name.clone(), position, is_done: row.is_done }).await?;
        statuses.insert(row.name, status.id);
    }

    let mut issues: HashMap<i32, u64> = HashMap::new();
    let mut parents = Vec::new();
    let mut positions: HashMap<u64, i32> = HashMap::new();
    for row in snapshot.issues {
        let status_id = statuses[&row.status];
        let position = positions.entry(status_id).or_default();

        let issue = create!(Issue {
            project: &project,
            status_id,
            number: row.number,
            issue_type: row.issue_type,
            title: row.title,
            description: row.description,
            priority: row.priority,
            position: *position,
            due_on: row.due_on,
        })
        .await?;

        for name in &row.labels {
            let label = Label::first_or_create(
                Label::project_id.eq(project.id) & Label::name.eq(name),
                create!(Label { .. }),
            )
            .await?;
            issue.labels().attach(&label).await?;
        }

        for body in row.comments {
            create!(Comment { issue: &issue, body }).await?;
        }

        *position += 1;
        issues.insert(row.number, issue.id);
        if let Some(parent) = row.parent {
            parents.push((issue.id, parent));
        }
    }

    // An epic can be created after its stories (e.g. backlog stories moved into a later epic).
    for (id, parent) in parents {
        update!(Issue::query().filter(Issue::id.eq(id)) { parent_id: Some(issues[&parent]) }).await?;
    }

    // Pages are listed parents first. Their links to each other use page ids, which differ here.
    let mut pages: HashMap<u64, u64> = HashMap::new();
    let mut positions: HashMap<Option<u64>, i32> = HashMap::new();
    let mut created = Vec::new();
    for row in snapshot.pages {
        let parent_id = row.parent_id.map(|id| pages[&id]);
        let position = positions.entry(parent_id).or_default();

        let page = create!(Page {
            project: &project,
            parent_id,
            title: row.title,
            body: row.body,
            position: *position,
        })
        .await?;

        *position += 1;
        pages.insert(row.id, page.id);
        created.push(page);
    }

    for mut page in created {
        let body = relink(&page.body, &pages);
        if body != page.body {
            update!(page { body }).await?;
        }
    }

    Ok(())
}

fn relink(body: &str, pages: &HashMap<u64, u64>) -> String {
    // A marker stops a link that was already rewritten from being rewritten again.
    let mut body = body.to_owned();
    for (old, new) in pages {
        body = body.replace(&format!("](/pages/{old})"), &format!("](/pages/\u{0}{new})"));
    }

    body.replace("](/pages/\u{0}", "](/pages/")
}
