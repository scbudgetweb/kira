use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::Status;

#[laravel::input]
#[validate(anyone)]
pub struct StatusPosition {
    #[validate(required, min_value(0))]
    pub position: i32,
}

pub async fn update(status: Status, Valid(form): Valid<StatusPosition>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut ids = Status::query()
            .filter(Status::project_id.eq(status.project_id) & Status::id.ne(status.id))
            .order_by(Status::position)
            .order_by(Status::id)
            .pluck(Status::id)
            .await?;

        let index = usize::try_from(form.position).unwrap_or(0).min(ids.len());
        ids.insert(index, status.id);

        for (position, id) in (0..).zip(ids) {
            update!(Status::query().filter(Status::id.eq(id)) { position }).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}
