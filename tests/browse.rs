use app::models::{Issue, Project};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn issue_keys_redirect_to_the_issue(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let issue = create!(Issue::factory() { project: &project, status: &status, number: 12 }).await?;

    app.get(format!("/browse/{}-12", project.key.to_lowercase()))
        .await
        .assert_redirect_to(format!("/issues/{}", issue.id));

    app.get(format!("/browse/{}-99", project.key)).await.assert_not_found();
    app.get("/browse/nonsense").await.assert_not_found();

    Ok(())
}
