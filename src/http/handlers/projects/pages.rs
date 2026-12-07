use laravel::inertia::{self, Page as InertiaPage, Props, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{Page, Project};

#[laravel::input(fills = Page)]
#[validate(anyone)]
pub struct PageForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(200000))]
    pub body: String,
    pub parent_id: Option<u64>,
}

#[laravel::query]
pub struct NewPageQuery {
    pub parent_id: Option<u64>,
}

pub async fn index(project: Project) -> laravel::Result<Response> {
    let first = Page::query()
        .filter(Page::project_id.eq(project.id) & Page::parent_id.is_null())
        .order_by(Page::position)
        .order_by(Page::id)
        .first()
        .await?;

    if let Some(page) = first {
        return Ok(redirect!(show, &page).into_response());
    }

    Ok(inertia::render("Docs/Empty", props! { project, pages => Vec::<Value>::new() }).into_response())
}

pub async fn create(project: Project, Query(query): Query<NewPageQuery>) -> laravel::Result<InertiaPage> {
    let pages = tree(project.id).await?;

    Ok(inertia::render(
        "Docs/Edit",
        props! { project, pages, page => Value::Null, parent_id => query.parent_id },
    ))
}

pub async fn store(project: Project, Valid(form): Valid<PageForm>) -> laravel::Result<Redirect> {
    let page = insert(&project, form).await?;

    inertia::flash("success", "Page created.")?;

    Ok(redirect!(show, &page))
}

pub async fn show(page: Page) -> laravel::Result<InertiaPage> {
    Ok(inertia::render("Docs/Show", page_props(page).await?))
}

pub async fn edit(page: Page) -> laravel::Result<InertiaPage> {
    let mut props = page_props(page).await?;
    props.insert("parent_id", Value::Null);

    Ok(inertia::render("Docs/Edit", props))
}

pub async fn update(mut page: Page, Valid(form): Valid<PageForm>) -> laravel::Result<Redirect> {
    save(&mut page, form).await?;

    inertia::flash("success", "Page saved.")?;

    Ok(redirect!(show, &page))
}

pub async fn destroy(page: Page) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(page.project_id).await?;

    page.delete().await?;

    inertia::flash("success", "Page deleted.")?;

    Ok(redirect!(index, &project))
}

pub async fn insert(project: &Project, form: PageForm) -> laravel::Result<Page> {
    if let Some(parent_id) = form.parent_id {
        let parent_in_project = Page::query()
            .filter(Page::id.eq(parent_id) & Page::project_id.eq(project.id))
            .exists()
            .await?;

        if !parent_in_project {
            invalid!(parent_id => "Pick a parent page from this project.");
        }
    }

    let position = Page::next_position(project.id, form.parent_id).await?;

    create!(Page {
        project,
        position,
        ..form
    })
    .await
}

pub async fn save(page: &mut Page, form: PageForm) -> laravel::Result<()> {
    if let Some(parent_id) = form.parent_id
        && !page.is_valid_parent(parent_id).await?
    {
        invalid!(parent_id => "A page can't be moved under itself or one of its own sub-pages.");
    }

    let position = if form.parent_id == page.parent_id {
        page.position
    } else {
        Page::next_position(page.project_id, form.parent_id).await?
    };

    update!(page { position, ..form }).await?;

    Ok(())
}

async fn page_props(page: Page) -> laravel::Result<Props> {
    let project = Project::find_or_fail(page.project_id).await?;
    let pages = tree(project.id).await?;

    Ok(props! { project, pages, page })
}

async fn tree(project_id: u64) -> laravel::Result<Vec<Value>> {
    let pages = Page::tree_of(project_id).await?;

    Ok(pages
        .iter()
        .map(|page| json!({ "id": page.id, "parent_id": page.parent_id, "title": page.title }))
        .collect())
}
