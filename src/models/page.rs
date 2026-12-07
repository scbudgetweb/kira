use laravel::db;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::models::Project;

#[model]
pub struct Page {
    pub id: u64,
    pub project_id: u64,
    pub parent_id: Option<u64>,
    pub title: String,
    #[default]
    pub body: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to]
    pub parent: BelongsTo<Option<Page>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Page>,
}

impl Page {
    pub async fn tree_of(project_id: u64) -> laravel::Result<Vec<Page>> {
        Page::query()
            .filter(Page::project_id.eq(project_id))
            .order_by(Page::position)
            .order_by(Page::id)
            .get()
            .await
    }

    pub async fn next_position(project_id: u64, parent_id: Option<u64>) -> laravel::Result<i32> {
        let last = Page::siblings(project_id, parent_id).max(Page::position).await?;

        Ok(last.map_or(0, |position: i32| position + 1))
    }

    pub async fn is_valid_parent(&self, parent_id: u64) -> laravel::Result<bool> {
        let mut current = Some(parent_id);

        while let Some(id) = current {
            if id == self.id {
                return Ok(false);
            }

            let Some(page) = Page::find(id).await? else {
                return Ok(false);
            };

            if page.project_id != self.project_id {
                return Ok(false);
            }

            current = page.parent_id;
        }

        Ok(true)
    }

    pub async fn move_to(&mut self, parent_id: Option<u64>, position: i32) -> laravel::Result<()> {
        let (project_id, id) = (self.project_id, self.id);

        db::transaction(async |_| {
            let mut ids = Page::siblings(project_id, parent_id)
                .filter(Page::id.ne(id))
                .order_by(Page::position)
                .order_by(Page::id)
                .pluck(Page::id)
                .await?;

            let index = usize::try_from(position.max(0)).unwrap_or(0).min(ids.len());
            ids.insert(index, id);

            for (position, sibling) in (0..).zip(ids) {
                update!(Page::query().filter(Page::id.eq(sibling)) { position, parent_id }).await?;
            }

            Ok(())
        })
        .await?;

        self.parent_id = parent_id;
        self.position = position;

        Ok(())
    }

    fn siblings(project_id: u64, parent_id: Option<u64>) -> db::Builder<Page> {
        let query = Page::query().filter(Page::project_id.eq(project_id));

        match parent_id {
            Some(parent_id) => query.filter(Page::parent_id.eq(parent_id)),
            None => query.filter(Page::parent_id.is_null()),
        }
    }
}

#[factory(Page)]
pub struct PageFactory;

impl PageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Page> {
        create!(Page {
            project: Project::factory(),
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }
}
