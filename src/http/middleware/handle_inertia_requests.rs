use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Project, Setting};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let setting = Setting::current().await?;
        let logo_url = setting.logo_url().await?;
        let projects = Project::query().order_by(Project::name).get().await?;

        Ok(props! {
            settings => json!({
                "app_name": setting.app_name,
                "theme": setting.theme,
                "dark_theme": setting.dark_theme,
                "appearance": setting.appearance,
                "logo_url": logo_url,
            }),
            projects => projects
                .iter()
                .map(|project| json!({ "id": project.id, "name": project.name, "key": project.key }))
                .collect::<Vec<_>>(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
