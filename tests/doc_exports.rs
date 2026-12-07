use std::io::Read;

use app::actions::docs;
use app::models::{Page, Project};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn docs_download_as_a_single_markdown_file(app: Application) -> laravel::Result<()> {
    let project = create!(Project::factory() { name: "Kira", key: "KIRA" }).await?;
    let overview = create!(Page::factory() { project: &project, title: "Overview", body: "What Kira is." }).await?;
    create!(Page::factory() { project: &project, parent_id: overview.id, title: "Goals", body: "Ship it." }).await?;

    let response = app
        .get(format!("/projects/{}/docs/export?format=markdown", project.id))
        .await;

    response.assert_ok().assert_download("KIRA-docs.md");
    let text = response.text();
    assert!(text.starts_with("# Kira documentation"));
    assert!(text.contains("- Overview\n  - Goals"));
    assert!(text.contains("## Overview\n\nWhat Kira is."));
    assert!(text.contains("### Goals\n\nShip it."));

    Ok(())
}

#[laravel::test]
async fn docs_download_as_a_zip_with_folders_and_images(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let project = create!(Project::factory() { name: "Kira", key: "KIRA" }).await?;
    let image = format!("docs/{}/diagram.png", project.id);
    disk.put(&image, b"png".as_slice()).await?;

    let overview = create!(Page::factory() { project: &project, title: "Overview", body: "Intro" }).await?;
    create!(Page::factory() {
        project: &project,
        parent_id: overview.id,
        title: "Architecture",
        body: format!("![diagram](/storage/{image})"),
    })
    .await?;

    let response = app
        .get(format!("/projects/{}/docs/export?format=zip", project.id))
        .await;
    response.assert_ok().assert_download("KIRA-docs.zip");

    let pages = Page::tree_of(project.id).await?;
    let bytes = docs::zip(&project, &pages).await?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    let mut read = |name: &str| -> String {
        let mut contents = String::new();
        archive
            .by_name(name)
            .expect(name)
            .read_to_string(&mut contents)
            .expect("utf-8");
        contents
    };

    assert!(
        read("KIRA-docs/README.md")
            .contains("- [Overview](01-overview.md)\n  - [Architecture](01-overview/01-architecture.md)")
    );
    assert_eq!(read("KIRA-docs/01-overview.md"), "# Overview\n\nIntro\n");
    assert!(read("KIRA-docs/01-overview/01-architecture.md").contains("![diagram](../images/diagram.png)"));
    assert_eq!(read("KIRA-docs/images/diagram.png"), "png");

    Ok(())
}
