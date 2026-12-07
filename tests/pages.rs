use app::models::{Page, Project};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn docs_open_the_first_page_or_an_empty_state(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.get(format!("/projects/{}/pages", project.id))
        .await
        .assert_inertia()
        .component("Docs/Empty");

    let page = create!(Page::factory() { project: &project, title: "Overview" }).await?;

    app.get(format!("/projects/{}/pages", project.id))
        .await
        .assert_redirect_to(format!("/pages/{}", page.id));

    Ok(())
}

#[laravel::test]
async fn pages_can_be_created_under_a_parent(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let parent = create!(Page::factory() { project: &project, title: "Architecture" }).await?;

    app.post(format!("/projects/{}/pages", project.id))
        .json(json!({ "title": "Database", "body": "# Tables", "parent_id": parent.id }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "pages",
        json!({ "project_id": project.id, "parent_id": parent.id, "title": "Database", "position": 0 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_parent_must_belong_to_the_same_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let elsewhere = Page::factory().create().await?;

    app.post(format!("/projects/{}/pages", project.id))
        .form([("title", "Lost"), ("parent_id", &elsewhere.id.to_string())])
        .await
        .assert_invalid(&["parent_id"]);

    Ok(())
}

#[laravel::test]
async fn a_page_cant_move_under_its_own_sub_page(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let parent = create!(Page::factory() { project: &project }).await?;
    let child = create!(Page::factory() { project: &project, parent_id: parent.id }).await?;

    app.put(format!("/pages/{}", parent.id))
        .form([("title", "Loop"), ("parent_id", &child.id.to_string())])
        .await
        .assert_invalid(&["parent_id"]);

    Ok(())
}

#[laravel::test]
async fn pages_can_be_edited_and_moved_to_the_top_level(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let parent = create!(Page::factory() { project: &project }).await?;
    let child = create!(Page::factory() { project: &project, parent_id: parent.id }).await?;

    app.put(format!("/pages/{}", child.id))
        .json(json!({ "title": "Renamed", "body": "Updated", "parent_id": null }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "pages",
        json!({ "id": child.id, "title": "Renamed", "body": "Updated", "parent_id": null, "position": 1 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn pages_can_be_reordered_among_siblings(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let first = create!(Page::factory() { project: &project, position: 0 }).await?;
    let second = create!(Page::factory() { project: &project, position: 1 }).await?;

    app.patch(format!("/pages/{}/position", second.id))
        .form([("position", "0")])
        .await
        .assert_redirect();

    let order: Vec<u64> = Page::tree_of(project.id).await?.iter().map(|page| page.id).collect();
    assert_eq!(order, [second.id, first.id]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_page_deletes_its_sub_pages(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let parent = create!(Page::factory() { project: &project }).await?;
    let child = create!(Page::factory() { project: &project, parent_id: parent.id }).await?;

    app.delete(format!("/pages/{}", parent.id))
        .await
        .assert_redirect_to(format!("/projects/{}/pages", project.id));

    app.assert_model_missing(&child).await;

    Ok(())
}

#[laravel::test]
async fn images_can_be_uploaded_for_pages(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let project = Project::factory().create().await?;

    let response = app
        .post(format!("/projects/{}/page-images", project.id))
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("diagram.png", 32, 32))
        .await;

    response.assert_ok();
    let url = response.json()["url"].as_str().expect("url").to_owned();
    let prefix = format!("/storage/docs/{}/", project.id);

    assert!(url.starts_with(&prefix));
    disk.assert_exists(url.trim_start_matches("/storage/")).await;

    Ok(())
}
