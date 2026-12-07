use laravel::inertia;
use laravel::prelude::*;

use crate::models::Label;

pub async fn destroy(label: Label) -> laravel::Result<Redirect> {
    let message = format!("Label {} deleted.", label.name);
    label.delete().await?;

    inertia::flash("success", message)?;

    Ok(Redirect::back())
}
