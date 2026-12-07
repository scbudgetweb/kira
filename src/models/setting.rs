use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

pub const THEMES: [&str; 12] = [
    "light",
    "dark",
    "corporate",
    "business",
    "nord",
    "dim",
    "winter",
    "night",
    "emerald",
    "sunset",
    "cupcake",
    "lofi",
];

/// Which theme the app shows: the light one, the dark one, or whichever matches the OS.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    Light,
    Dark,
    System,
}

#[model]
pub struct Setting {
    pub id: u64,
    #[default]
    pub app_name: String,
    #[default]
    pub theme: String,
    #[default]
    pub dark_theme: String,
    #[default]
    pub appearance: Appearance,
    pub logo_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    pub async fn current() -> laravel::Result<Self> {
        match Self::query().order_by(Self::id).first().await? {
            Some(setting) => Ok(setting),
            None => create!(Setting {}).await,
        }
    }

    pub async fn logo_url(&self) -> laravel::Result<Option<String>> {
        let Some(path) = &self.logo_path else {
            return Ok(None);
        };

        Ok(Some(storage::disk("public")?.url(path).await?))
    }
}
