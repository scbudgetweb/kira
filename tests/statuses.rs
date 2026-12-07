use app::models::{Issue, Project, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn new_statuses_go_to_the_end(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;

    app.post(format!("/projects/{}/statuses", project.id))
        .form([("name", "Review")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "statuses",
        json!({ "project_id": project.id, "name": "Review", "position": 3, "is_done": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn statuses_can_be_renamed_and_marked_done(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;

    app.put(format!("/statuses/{}", status.id))
        .form([("name", "Backlog"), ("is_done", "1")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "statuses",
        json!({ "id": status.id, "name": "Backlog", "is_done": true }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn statuses_with_issues_cant_be_deleted(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    create!(Issue::factory() { project: &project, status: &status }).await?;

    app.delete(format!("/statuses/{}", status.id))
        .await
        .assert_invalid(&["status"]);

    app.assert_model_exists(&status).await;

    Ok(())
}

#[laravel::test]
async fn the_last_status_cant_be_deleted(app: Application) -> laravel::Result<()> {
    let status = Status::factory().create().await?;

    app.delete(format!("/statuses/{}", status.id))
        .await
        .assert_invalid(&["status"]);

    app.assert_model_exists(&status).await;

    Ok(())
}

#[laravel::test]
async fn statuses_can_be_reordered(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let complete = Status::first_where(Status::project_id.eq(project.id) & Status::name.eq("Complete"))
        .await?
        .expect("default status");

    app.patch(format!("/statuses/{}/position", complete.id))
        .form([("position", "0")])
        .await
        .assert_redirect();

    let names = project
        .statuses()
        .order_by(Status::position)
        .pluck(Status::name)
        .await?;

    assert_eq!(names, ["Complete", "New", "In Progress"]);

    Ok(())
}
