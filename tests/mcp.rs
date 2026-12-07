use app::models::{Issue, IssueType, Page, Project};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn rpc(app: &Application, method: &str, params: Value) -> Value {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
        .await
        .assert_ok()
        .json()
}

/// Calls a tool and returns its parsed result, or its error text as a JSON string.
async fn tool(app: &Application, name: &str, arguments: Value) -> (Value, bool) {
    let reply = rpc(app, "tools/call", json!({ "name": name, "arguments": arguments })).await;
    let result = &reply["result"];
    let text = result["content"][0]["text"].as_str().unwrap().to_owned();
    let is_error = result["isError"].as_bool().unwrap_or(false);

    if is_error {
        (Value::String(text), true)
    } else {
        (serde_json::from_str(&text).unwrap(), false)
    }
}

#[laravel::test]
async fn it_initializes_and_lists_tools(app: Application) {
    let reply = rpc(
        &app,
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "capabilities": {} }),
    )
    .await;

    assert_eq!(reply["id"], 1);
    assert_eq!(reply["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(reply["result"]["serverInfo"]["name"], "kira");
    assert!(reply["result"]["instructions"].as_str().unwrap().contains("epic"));

    let reply = rpc(&app, "tools/list", json!({})).await;
    let names: Vec<&str> = reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();

    assert!(names.contains(&"create_issue"));
    assert!(names.contains(&"update_page"));

    let reply = rpc(&app, "nonsense", json!({})).await;
    assert_eq!(reply["error"]["code"], -32601);
}

#[laravel::test]
async fn notifications_are_accepted_without_a_reply(app: Application) {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .await
        .assert_status(202);

    app.get("/api/mcp").await.assert_status(405);
}

#[laravel::test]
async fn it_creates_and_lists_projects(app: Application) -> laravel::Result<()> {
    let (project, is_error) = tool(&app, "create_project", json!({ "name": "Shop", "key": "shop" })).await;

    assert!(!is_error, "{project}");
    assert_eq!(project["key"], "SHOP");
    assert_eq!(project["statuses"][2]["name"], "Complete");
    assert_eq!(project["statuses"][2]["is_done"], true);

    let (error, is_error) = tool(&app, "create_project", json!({ "name": "Again", "key": "SHOP" })).await;
    assert!(is_error);
    assert!(error.as_str().unwrap().contains("key"), "{error}");

    let (projects, _) = tool(&app, "list_projects", json!({})).await;
    assert_eq!(projects[0]["key"], "SHOP");

    Ok(())
}

#[laravel::test]
async fn it_creates_moves_and_lists_issues(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let key = project.key.as_str();

    let (epic, _) = tool(
        &app,
        "create_issue",
        json!({ "project": key, "title": "Plan 03", "issue_type": "epic" }),
    )
    .await;
    assert_eq!(epic["key"], format!("{key}-1"));
    assert_eq!(epic["status"], "New");

    let (story, is_error) = tool(
        &app,
        "create_issue",
        json!({ "project": key, "title": "Build it", "issue_type": "story", "parent": format!("{key}-1"), "priority": "high" }),
    )
    .await;
    assert!(!is_error, "{story}");
    assert_eq!(story["parent"], format!("{key}-1"));
    assert_eq!(story["priority"], "high");

    let (story, _) = tool(
        &app,
        "update_issue",
        json!({ "key": format!("{key}-2"), "status": "complete" }),
    )
    .await;
    assert_eq!(story["status"], "Complete");
    assert_eq!(story["is_done"], true);
    assert_eq!(story["title"], "Build it");

    let (epic, _) = tool(&app, "get_issue", json!({ "key": format!("{key}-1") })).await;
    assert_eq!(epic["children"][0]["key"], format!("{key}-2"));
    assert!(epic["url"].as_str().unwrap().contains("/issues/"));

    let (done, _) = tool(&app, "list_issues", json!({ "project": key, "status": "Complete" })).await;
    assert_eq!(done.as_array().unwrap().len(), 1);

    let (story, _) = tool(&app, "update_issue", json!({ "key": format!("{key}-2"), "parent": "" })).await;
    assert_eq!(story["parent"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn issue_tools_follow_the_same_rules_as_the_web_ui(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    create!(Issue::factory() { project: &project, status: &status, number: 1, issue_type: IssueType::Task }).await?;
    let key = project.key.as_str();

    let (error, is_error) = tool(
        &app,
        "create_issue",
        json!({ "project": key, "title": "x", "parent": format!("{key}-1") }),
    )
    .await;
    assert!(is_error);
    assert_eq!(error, "Pick an epic from this project.");

    let (error, _) = tool(
        &app,
        "create_issue",
        json!({ "project": key, "title": "x", "status": "Doing" }),
    )
    .await;
    assert_eq!(
        error,
        "There's no status Doing. Pick one of: New, In Progress, Complete."
    );

    let (error, _) = tool(&app, "create_issue", json!({ "project": key, "title": "" })).await;
    assert!(error.as_str().unwrap().contains("title"), "{error}");

    let (error, _) = tool(&app, "get_issue", json!({ "key": "NOPE-1" })).await;
    assert!(error.as_str().unwrap().contains("NOPE"), "{error}");

    let (error, _) = tool(&app, "create_issue", json!({ "project": key })).await;
    assert!(error.as_str().unwrap().starts_with("Invalid arguments"), "{error}");

    let (error, _) = tool(&app, "delete_everything", json!({})).await;
    assert_eq!(error, "Unknown tool delete_everything.");

    Ok(())
}

#[laravel::test]
async fn it_writes_docs_pages(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let key = project.key.as_str();

    let (root, _) = tool(
        &app,
        "create_page",
        json!({ "project": key, "title": "Overview", "body": "# Hi" }),
    )
    .await;
    let root_id = root["id"].as_u64().unwrap();

    let (child, is_error) = tool(
        &app,
        "create_page",
        json!({ "project": key, "title": "Setup", "parent_id": root_id }),
    )
    .await;
    assert!(!is_error, "{child}");
    let child_id = child["id"].as_u64().unwrap();

    let (pages, _) = tool(&app, "list_pages", json!({ "project": key })).await;
    assert_eq!(pages.as_array().unwrap().len(), 2);

    let (error, is_error) = tool(&app, "update_page", json!({ "id": root_id, "parent_id": child_id })).await;
    assert!(is_error);
    assert_eq!(error, "A page can't be moved under itself or one of its own sub-pages.");

    let (child, _) = tool(
        &app,
        "update_page",
        json!({ "id": child_id, "body": "Run it.", "parent_id": 0 }),
    )
    .await;
    assert_eq!(child["parent_id"], Value::Null);
    assert_eq!(child["title"], "Setup");

    let page = Page::find_or_fail(child_id).await?;
    assert_eq!(page.body, "Run it.");

    Ok(())
}

#[laravel::test]
async fn issue_tools_handle_labels_due_dates_and_comments(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let key = project.key.as_str();
    let issue_key = format!("{key}-1");

    let (issue, is_error) = tool(
        &app,
        "create_issue",
        json!({ "project": key, "title": "Launch", "labels": ["release", "web"], "due_on": "2027-03-01" }),
    )
    .await;
    assert!(!is_error, "{issue}");
    assert_eq!(issue["labels"], json!(["release", "web"]));
    assert_eq!(issue["due_on"], "2027-03-01");

    let (issue, _) = tool(&app, "update_issue", json!({ "key": issue_key, "title": "Launch day" })).await;
    assert_eq!(
        issue["labels"],
        json!(["release", "web"]),
        "labels are kept when not passed"
    );
    assert_eq!(issue["due_on"], "2027-03-01");

    let (issue, _) = tool(
        &app,
        "update_issue",
        json!({ "key": issue_key, "labels": ["web"], "due_on": "" }),
    )
    .await;
    assert_eq!(issue["labels"], json!(["web"]));
    assert_eq!(issue["due_on"], Value::Null);

    let (error, is_error) = tool(&app, "update_issue", json!({ "key": issue_key, "due_on": "next week" })).await;
    assert!(is_error);
    assert_eq!(error, "next week isn't a date. Use YYYY-MM-DD.");

    let (found, _) = tool(&app, "list_issues", json!({ "project": key, "label": "web" })).await;
    assert_eq!(found.as_array().unwrap().len(), 1);
    let (found, _) = tool(&app, "list_issues", json!({ "project": key, "label": "release" })).await;
    assert_eq!(found.as_array().unwrap().len(), 0);

    let (issue, _) = tool(
        &app,
        "add_comment",
        json!({ "key": issue_key, "body": "Deployed to staging." }),
    )
    .await;
    assert_eq!(issue["comments"][0]["body"], "Deployed to staging.");

    let (error, is_error) = tool(&app, "add_comment", json!({ "key": issue_key, "body": "" })).await;
    assert!(is_error);
    assert!(error.as_str().unwrap().contains("body"), "{error}");

    Ok(())
}
