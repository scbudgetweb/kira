pub mod kira;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    kira::kira().await?;

    Ok(())
}
