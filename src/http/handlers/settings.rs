use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::mcp;
use crate::models::{Setting, THEMES};

#[laravel::input(fills = Setting)]
#[validate(anyone)]
pub struct SettingsForm {
    #[validate(required, max_length(50))]
    pub app_name: String,
    #[validate(required)]
    pub theme: String,
    #[validate(required)]
    pub dark_theme: String,
}

pub async fn show() -> laravel::Result<Page> {
    let mcp_url = route!(mcp::store)?;

    Ok(inertia::render("Settings/Show", props! { themes => THEMES, mcp_url }))
}

pub async fn update(Valid(form): Valid<SettingsForm>) -> laravel::Result<Redirect> {
    if !THEMES.contains(&form.theme.as_str()) {
        invalid!(theme => "Pick one of the listed themes.");
    }

    if !THEMES.contains(&form.dark_theme.as_str()) {
        invalid!(dark_theme => "Pick one of the listed themes.");
    }

    let mut setting = Setting::current().await?;
    update!(setting { ..form }).await?;

    inertia::flash("success", "Settings saved.")?;

    Ok(Redirect::back())
}
