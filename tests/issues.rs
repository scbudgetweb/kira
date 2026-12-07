use app::models::{Issue, IssueType, Project, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn issues_get_sequential_numbers_and_go_to_the_end_of_their_status(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;

    for title in ["First", "Second"] {
        app.post(format!("/projects/{}/issues", project.id))
            .form([
                ("title", title),
                ("issue_type", "story"),
                ("priority", "high"),
                ("status_id", &status.id.to_string()),
                ("parent_id", ""),
                ("description", ""),
            ])
            .await
            .assert_redirect();
    }

    app.assert_database_has("issues", json!({ "title": "First", "number": 1, "position": 0 }))
        .await;
    app.assert_database_has("issues", json!({ "title": "Second", "number": 2, "position": 1 }))
        .await;
    app.assert_database_has("projects", json!({ "id": project.id, "next_number": 3 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn issues_must_use_a_status_from_their_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let elsewhere = Status::factory().create().await?;

    app.post(format!("/projects/{}/issues", project.id))
        .form([
            ("title", "Lost"),
            ("issue_type", "task"),
            ("priority", "medium"),
            ("status_id", &elsewhere.id.to_string()),
        ])
        .await
        .assert_invalid(&["status_id"]);

    app.assert_database_missing("issues", json!({ "title": "Lost" })).await;

    Ok(())
}

#[laravel::test]
async fn an_issues_parent_must_be_an_epic(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let story = create!(Issue::factory() { project: &project, status: &status, issue_type: IssueType::Story }).await?;

    app.post(format!("/projects/{}/issues", project.id))
        .form([
            ("title", "Child"),
            ("issue_type", "task"),
            ("priority", "medium"),
            ("status_id", &status.id.to_string()),
            ("parent_id", &story.id.to_string()),
        ])
        .await
        .assert_invalid(&["parent_id"]);

    Ok(())
}

#[laravel::test]
async fn epics_list_their_children(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let epic = create!(Issue::factory() { project: &project, status: &status, issue_type: IssueType::Epic }).await?;
    create!(Issue::factory() { project: &project, status: &status, parent_id: epic.id }).await?;

    app.get(format!("/issues/{}", epic.id))
        .await
        .assert_inertia()
        .component("Issues/Show")
        .has_count("issue.children", 1)
        .has("issue.children.0.status");

    Ok(())
}

#[laravel::test]
async fn changing_an_issues_status_moves_it_to_the_end(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let statuses = project.statuses().order_by(Status::position).get().await?;
    let (new, done) = (&statuses[0], &statuses[2]);
    create!(Issue::factory() { project: &project, status: done, position: 0 }).await?;
    let issue = create!(Issue::factory() { project: &project, status: new }).await?;

    app.put(format!("/issues/{}", issue.id))
        .form([
            ("title", "Finished"),
            ("issue_type", "task"),
            ("priority", "low"),
            ("status_id", &done.id.to_string()),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "issues",
        json!({ "id": issue.id, "title": "Finished", "status_id": done.id, "position": 1 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_issue_list_filters_by_type(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    create!(Issue::factory() { project: &project, status: &status, issue_type: IssueType::Bug }).await?;
    create!(Issue::factory() { project: &project, status: &status, issue_type: IssueType::Story }).await?;

    app.get(format!("/projects/{}/issues?issue_type=bug", project.id))
        .await
        .assert_inertia()
        .component("Issues/Index")
        .has_count("issues", 1)
        .equals("issues.0.issue_type", "bug");

    Ok(())
}

#[laravel::test]
async fn issues_can_be_deleted(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let issue = create!(Issue::factory() { project: &project, status: &status }).await?;

    app.delete(format!("/issues/{}", issue.id))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    app.assert_model_missing(&issue).await;

    Ok(())
}
