use app::models::{Comment, Issue, Label, Page, Project};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_default_seeder_loads_kiras_own_project(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    app.seed(seeders::kira::kira).await;

    let project = Project::query().filter(Project::key.eq("KIRA")).first_or_fail().await?;
    let issues = project.issues().count().await?;
    let pages = Page::tree_of(project.id).await?;

    assert_eq!(Project::query().count().await?, 1);
    assert!(issues >= 30, "{issues} issues");
    assert_eq!(i64::from(project.next_number) - 1, issues as i64);
    assert!(pages.len() >= 6);

    let story = project
        .issues()
        .filter(Issue::number.eq(29))
        .with(Issue::parent)
        .first_or_fail()
        .await?;
    assert_eq!(story.parent.as_ref().map(|parent| parent.number), Some(28));

    let mut labelled = project.issues().filter(Issue::number.eq(14)).first_or_fail().await?;
    labelled.load(Issue::labels).await?;
    assert_eq!(
        labelled
            .labels
            .iter()
            .map(|label| label.name.as_str())
            .collect::<Vec<_>>(),
        ["issues"]
    );
    assert!(project.labels().count().await? >= 2);
    assert!(Comment::query().count().await? >= 1);
    assert_eq!(
        Label::query().filter(Label::project_id.ne(project.id)).count().await?,
        0
    );

    let ids: Vec<String> = pages.iter().map(|page| format!("](/pages/{})", page.id)).collect();
    for page in &pages {
        for link in page.body.match_indices("](/pages/").map(|(at, _)| &page.body[at..]) {
            assert!(
                ids.iter().any(|id| link.starts_with(id)),
                "{}: broken link {}",
                page.title,
                &link[..20]
            );
        }
    }

    Ok(())
}
