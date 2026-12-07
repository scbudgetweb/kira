use laravel::http::Download;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::actions::docs;
use crate::models::{Page, Project};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Markdown,
    Zip,
}

#[laravel::query]
pub struct ExportQuery {
    #[default = Format::Markdown]
    pub format: Format,
}

pub async fn show(project: Project, Query(query): Query<ExportQuery>) -> laravel::Result<Download> {
    let pages = Page::tree_of(project.id).await?;

    Ok(match query.format {
        Format::Markdown => Download::new(format!("{}-docs.md", project.key), docs::markdown(&project, &pages)),
        Format::Zip => Download::new(format!("{}-docs.zip", project.key), docs::zip(&project, &pages).await?),
    })
}
