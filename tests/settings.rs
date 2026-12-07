use app::models::{Appearance, Setting};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn settings_show_the_claude_code_connect_command_url(app: Application) {
    app.get("/settings")
        .await
        .assert_inertia()
        .component("Settings/Show")
        .satisfies("mcp_url", |url: String| url.ends_with("/api/mcp"));
}

#[laravel::test]
async fn the_app_name_and_theme_can_be_changed(app: Application) -> laravel::Result<()> {
    app.put("/settings")
        .form([("app_name", "Tracker"), ("theme", "nord"), ("dark_theme", "night")])
        .await
        .assert_redirect();

    let setting = Setting::current().await?;
    assert_eq!(
        (
            setting.app_name.as_str(),
            setting.theme.as_str(),
            setting.dark_theme.as_str()
        ),
        ("Tracker", "nord", "night")
    );

    Ok(())
}

#[laravel::test]
async fn unknown_themes_are_rejected(app: Application) {
    app.put("/settings")
        .form([("app_name", "Kira"), ("theme", "neon"), ("dark_theme", "dark")])
        .await
        .assert_invalid(&["theme"]);
    app.put("/settings")
        .form([("app_name", "Kira"), ("theme", "light"), ("dark_theme", "void")])
        .await
        .assert_invalid(&["dark_theme"]);
}

#[laravel::test]
async fn a_logo_can_be_uploaded_and_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;

    app.post("/settings/logo")
        .attach("logo", Attachment::fake_image("logo.png", 64, 64))
        .await
        .assert_redirect();

    let path = Setting::current().await?.logo_path.expect("logo was stored");
    disk.assert_exists(&path).await;

    app.delete("/settings/logo").await.assert_redirect();

    disk.assert_missing(&path).await;
    assert!(Setting::current().await?.logo_path.is_none());

    Ok(())
}

#[laravel::test]
async fn logos_must_be_images(app: Application) {
    app.post("/settings/logo")
        .attach("logo", Attachment::fake("logo.pdf", 10))
        .await
        .assert_invalid(&["logo"]);
}

#[laravel::test]
async fn the_appearance_switch_is_saved(app: Application) -> laravel::Result<()> {
    assert_eq!(Setting::current().await?.appearance, Appearance::Light);

    app.put("/settings/appearance")
        .form([("appearance", "system")])
        .await
        .assert_redirect();
    assert_eq!(Setting::current().await?.appearance, Appearance::System);

    app.put("/settings/appearance")
        .form([("appearance", "sepia")])
        .await
        .assert_invalid(&["appearance"]);

    Ok(())
}
