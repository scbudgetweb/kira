use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage;

use crate::models::Setting;

#[laravel::input]
#[validate(anyone)]
pub struct LogoForm {
    #[validate(required, image, max_kilobytes(2048))]
    pub logo: UploadedFile,
}

pub async fn store(Valid(form): Valid<LogoForm>) -> laravel::Result<Redirect> {
    let mut setting = Setting::current().await?;
    let path = form.logo.store("logos").disk("public").await?;

    if let Some(old) = &setting.logo_path {
        storage::disk("public")?.delete(old).await?;
    }

    update!(setting { logo_path: path }).await?;

    inertia::flash("success", "Logo updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy() -> laravel::Result<Redirect> {
    let mut setting = Setting::current().await?;

    if let Some(path) = &setting.logo_path {
        storage::disk("public")?.delete(path).await?;
    }

    update!(setting {
        logo_path: None::<String>
    })
    .await?;

    inertia::flash("success", "Logo removed.")?;

    Ok(Redirect::back())
}
