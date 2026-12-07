use app::models::{Project, Status};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_sends_you_to_create_a_project_when_there_are_none(app: Application) {
    app.get("/").await.assert_redirect_to("/projects/create");
}

#[laravel::test]
async fn home_opens_the_first_project_board(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.get("/")
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    Ok(())
}

#[laravel::test]
async fn creating_a_project_adds_the_default_statuses(app: Application) -> laravel::Result<()> {
    app.post("/projects")
        .form([("name", "Kira"), ("key", "kira"), ("description", "")])
        .await
        .assert_redirect();

    let project = Project::first_where(Project::key.eq("KIRA"))
        .await?
        .expect("project was created");
    let statuses = project.statuses().order_by(Status::position).get().await?;
    let names: Vec<_> = statuses
        .iter()
        .map(|status| (status.name.as_str(), status.is_done))
        .collect();

    assert_eq!(names, [("New", false), ("In Progress", false), ("Complete", true)]);

    Ok(())
}

#[laravel::test]
async fn project_keys_must_be_unique_letters(app: Application) -> laravel::Result<()> {
    Project::factory()
        .state(|project, _| project.key("TAKEN"))
        .create()
        .await?;

    app.post("/projects")
        .form([("name", "One"), ("key", "taken")])
        .await
        .assert_invalid(&["key"]);

    app.post("/projects")
        .form([("name", "Two"), ("key", "AB-12")])
        .await
        .assert_invalid(&["key"]);

    Ok(())
}

#[laravel::test]
async fn the_board_shows_statuses_with_their_issues(app: Application) -> laravel::Result<()> {
    let project = Project::factory().with_default_statuses().create().await?;

    app.get(format!("/projects/{}", project.id))
        .await
        .assert_inertia()
        .component("Projects/Board")
        .has_count("project.statuses", 3)
        .has("project.statuses.0.issues");

    Ok(())
}

#[laravel::test]
async fn projects_can_be_renamed_keeping_their_own_key(app: Application) -> laravel::Result<()> {
    let project = Project::factory()
        .state(|project, _| project.key("KEEP"))
        .create()
        .await?;

    app.put(format!("/projects/{}", project.id))
        .form([("name", "Renamed"), ("key", "KEEP")])
        .await
        .assert_redirect();

    app.assert_database_has("projects", json!({ "id": project.id, "name": "Renamed" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_project_deletes_its_statuses_and_doc_images(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let project = Project::factory().with_default_statuses().create().await?;
    let image = format!("docs/{}/diagram.png", project.id);
    disk.put(&image, b"png".as_slice()).await?;

    app.delete(format!("/projects/{}", project.id))
        .await
        .assert_redirect_to("/projects");

    app.assert_model_missing(&project).await;
    app.assert_database_missing("statuses", json!({ "project_id": project.id }))
        .await;

    Ok(())
}
