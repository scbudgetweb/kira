use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::Project;

#[laravel::input]
#[validate(anyone)]
pub struct PageImage {
    #[validate(required, image, max_kilobytes(5120))]
    pub image: UploadedFile,
}

pub async fn store(project: Project, Valid(form): Valid<PageImage>) -> laravel::Result<Json<Value>> {
    let path = form.image.store(format!("docs/{}", project.id)).disk("public").await?;

    Ok(Json(json!({ "url": format!("/storage/{path}") })))
}
