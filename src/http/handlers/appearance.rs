use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Appearance, Setting};

#[laravel::input]
#[validate(anyone)]
pub struct AppearanceForm {
    pub appearance: Appearance,
}

pub async fn update(Valid(form): Valid<AppearanceForm>) -> laravel::Result<Redirect> {
    let mut setting = Setting::current().await?;
    update!(setting {
        appearance: form.appearance
    })
    .await?;

    Ok(Redirect::back())
}
