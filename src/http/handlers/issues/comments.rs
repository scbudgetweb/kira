use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Comment, Issue};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct CommentForm {
    #[validate(required, max_length(20000))]
    pub body: String,
}

pub async fn store(issue: Issue, Valid(form): Valid<CommentForm>) -> laravel::Result<Redirect> {
    create!(Comment { issue: &issue, ..form }).await?;

    inertia::flash("success", "Comment added.")?;

    Ok(Redirect::back())
}

pub async fn update(mut comment: Comment, Valid(form): Valid<CommentForm>) -> laravel::Result<Redirect> {
    update!(comment { ..form }).await?;

    inertia::flash("success", "Comment saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(comment: Comment) -> laravel::Result<Redirect> {
    comment.delete().await?;

    inertia::flash("success", "Comment deleted.")?;

    Ok(Redirect::back())
}
