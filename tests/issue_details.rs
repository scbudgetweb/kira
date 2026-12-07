use app::models::{Attachment, Comment, Issue, Label, Project};
use laravel::http::client::Attachment as Upload;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

async fn project_with_issue() -> laravel::Result<(Project, Issue)> {
    let project = Project::factory().with_default_statuses().create().await?;
    let status = project.first_status().await?;
    let issue = create!(Issue::factory() { project: &project, status: &status, number: 1 }).await?;

    Ok((project, issue))
}

#[laravel::test]
async fn issues_save_labels_and_a_due_date(app: Application) -> laravel::Result<()> {
    let (project, issue) = project_with_issue().await?;

    app.put(format!("/issues/{}", issue.id))
        .form([
            ("title", "Ship it"),
            ("issue_type", "task"),
            ("priority", "medium"),
            ("status_id", &issue.status_id.to_string()),
            ("due_on", "2027-01-15"),
            ("labels[]", "backend"),
            ("labels[]", " ui "),
            ("labels[]", "backend"),
        ])
        .await
        .assert_redirect();

    let mut issue = Issue::find_or_fail(issue.id).await?;
    issue.load(Issue::labels).await?;
    let mut names: Vec<&str> = issue.labels.iter().map(|label| label.name.as_str()).collect();
    names.sort_unstable();

    assert_eq!(names, ["backend", "ui"]);
    assert_eq!(issue.due_on.map(|date| date.to_string()).as_deref(), Some("2027-01-15"));

    // Leaving the labels out clears them, but the project keeps them for later.
    app.put(format!("/issues/{}", issue.id))
        .form([
            ("title", "Ship it"),
            ("issue_type", "task"),
            ("priority", "medium"),
            ("status_id", &issue.status_id.to_string()),
            ("due_on", ""),
        ])
        .await
        .assert_redirect();

    let mut issue = Issue::find_or_fail(issue.id).await?;
    issue.load(Issue::labels).await?;
    assert!(issue.labels.is_empty());
    assert!(issue.due_on.is_none());
    assert_eq!(project.labels().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_issue_list_filters_by_label(app: Application) -> laravel::Result<()> {
    let (project, issue) = project_with_issue().await?;
    let status = project.first_status().await?;
    create!(Issue::factory() { project: &project, status: &status, number: 2 }).await?;
    let label = create!(Label {
        project: &project,
        name: "urgent"
    })
    .await?;
    issue.labels().attach(&label).await?;

    app.get(format!("/projects/{}/issues?label_id={}", project.id, label.id))
        .await
        .assert_inertia()
        .component("Issues/Index")
        .has_count("issues", 1)
        .has_count("labels", 1);

    Ok(())
}

#[laravel::test]
async fn labels_can_be_deleted_from_project_settings(app: Application) -> laravel::Result<()> {
    let (project, issue) = project_with_issue().await?;
    let label = create!(Label {
        project: &project,
        name: "old"
    })
    .await?;
    issue.labels().attach(&label).await?;

    app.get(format!("/projects/{}/edit", project.id))
        .await
        .assert_inertia()
        .equals("labels.0.issues_count", 1);

    app.delete(format!("/labels/{}", label.id)).await.assert_redirect();

    app.assert_database_missing("labels", json!({ "id": label.id })).await;
    app.assert_database_missing("issue_label", json!({ "label_id": label.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn comments_can_be_added_edited_and_deleted(app: Application) -> laravel::Result<()> {
    let (_, issue) = project_with_issue().await?;

    app.post(format!("/issues/{}/comments", issue.id))
        .form([("body", "Looks **good**")])
        .await
        .assert_redirect();
    app.post(format!("/issues/{}/comments", issue.id))
        .form([("body", "")])
        .await
        .assert_invalid(&["body"]);

    let comment = Comment::query().first_or_fail().await?;
    assert_eq!(comment.issue_id, issue.id);

    app.put(format!("/comments/{}", comment.id))
        .form([("body", "Changed my mind")])
        .await
        .assert_redirect();
    app.assert_database_has("comments", json!({ "id": comment.id, "body": "Changed my mind" }))
        .await;

    app.get(format!("/issues/{}", issue.id))
        .await
        .assert_inertia()
        .has_count("issue.comments", 1);

    app.delete(format!("/comments/{}", comment.id)).await.assert_redirect();
    app.assert_database_missing("comments", json!({ "id": comment.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn files_can_be_attached_downloaded_and_deleted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let (project, issue) = project_with_issue().await?;

    app.post(format!("/issues/{}/attachments", issue.id))
        .attach("file", Upload::fake("Spec v2.pdf", 20))
        .await
        .assert_redirect();

    let attachment = Attachment::query().first_or_fail().await?;
    assert_eq!(attachment.name, "Spec v2.pdf");
    assert!(
        attachment
            .path
            .starts_with(&format!("attachments/{}/{}/", project.id, issue.id))
    );
    disk.assert_exists(&attachment.path).await;

    app.get(format!("/attachments/{}", attachment.id))
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "Spec v2.pdf");

    app.delete(format!("/attachments/{}", attachment.id))
        .await
        .assert_redirect();
    disk.assert_missing(&attachment.path).await;
    app.assert_database_missing("attachments", json!({ "id": attachment.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn attachments_are_limited_to_ten_megabytes(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let (_, issue) = project_with_issue().await?;

    app.post(format!("/issues/{}/attachments", issue.id))
        .attach("file", Upload::fake("huge.bin", 10_241))
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_issue_deletes_its_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let (_, issue) = project_with_issue().await?;

    app.post(format!("/issues/{}/attachments", issue.id))
        .attach("file", Upload::fake("notes.txt", 1))
        .await
        .assert_redirect();
    let attachment = Attachment::query().first_or_fail().await?;

    app.delete(format!("/issues/{}", issue.id)).await.assert_redirect();

    disk.assert_missing(&attachment.path).await;

    Ok(())
}
