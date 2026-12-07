use laravel::prelude::*;

use crate::models::Page;

#[laravel::input]
#[validate(anyone)]
pub struct PagePosition {
    #[validate(required, min_value(0))]
    pub position: i32,
}

pub async fn update(mut page: Page, Valid(form): Valid<PagePosition>) -> laravel::Result<Redirect> {
    let parent_id = page.parent_id;

    page.move_to(parent_id, form.position).await?;

    Ok(Redirect::back())
}
