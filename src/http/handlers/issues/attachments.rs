use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Attachment, Issue};

#[laravel::input]
#[validate(anyone)]
pub struct AttachmentForm {
    #[validate(required, max_kilobytes(10240))]
    pub file: UploadedFile,
}

pub async fn store(issue: Issue, Valid(form): Valid<AttachmentForm>) -> laravel::Result<Redirect> {
    let name = form.file.client_name().to_owned();
    let size = i64::try_from(form.file.size()).unwrap_or(i64::MAX);
    let path = form
        .file
        .store(Attachment::folder(issue.project_id, issue.id))
        .disk("public")
        .await?;

    create!(Attachment {
        issue: &issue,
        name,
        path,
        size
    })
    .await?;

    inertia::flash("success", "File attached.")?;

    Ok(Redirect::back())
}

/// Downloads the file under the name it was uploaded with; it's stored under a random one.
pub async fn show(attachment: Attachment) -> laravel::Result<FileResponse> {
    Ok(storage::disk("public")?
        .download(&attachment.path)?
        .name(&attachment.name))
}

pub async fn destroy(attachment: Attachment) -> laravel::Result<Redirect> {
    storage::disk("public")?.delete(&attachment.path).await?;
    attachment.delete().await?;

    inertia::flash("success", "Attachment deleted.")?;

    Ok(Redirect::back())
}
