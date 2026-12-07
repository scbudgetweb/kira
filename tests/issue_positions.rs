use app::models::{Issue, Project, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn dragging_an_issue_to_another_status_reorders_both_columns(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let statuses = project.statuses().order_by(Status::position).get().await?;
    let (todo, doing) = (&statuses[0], &statuses[1]);
    let moving = create!(Issue::factory() { project: &project, status: todo, position: 0 }).await?;
    let staying = create!(Issue::factory() { project: &project, status: todo, position: 1 }).await?;
    let first = create!(Issue::factory() { project: &project, status: doing, position: 0 }).await?;
    let second = create!(Issue::factory() { project: &project, status: doing, position: 1 }).await?;

    app.patch(format!("/issues/{}/position", moving.id))
        .form([("status_id", doing.id.to_string()), ("position", "1".to_owned())])
        .await
        .assert_redirect();

    let doing_order = Issue::query()
        .filter(Issue::status_id.eq(doing.id))
        .order_by(Issue::position)
        .pluck(Issue::id)
        .await?;

    assert_eq!(doing_order, [first.id, moving.id, second.id]);
    app.assert_database_has("issues", json!({ "id": staying.id, "position": 1 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn issues_cant_move_to_another_projects_status(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let issue = create!(Issue::factory() { project: &project, status: &status }).await?;
    let elsewhere = Status::factory().create().await?;

    app.patch(format!("/issues/{}/position", issue.id))
        .form([("status_id", elsewhere.id.to_string()), ("position", "0".to_owned())])
        .await
        .assert_invalid(&["status_id"]);

    app.assert_database_has("issues", json!({ "id": issue.id, "status_id": status.id }))
        .await;

    Ok(())
}
