use anyhow::Context;
use shared::db::MIGRATOR;
use shared::settings::Settings;
use shared::{db, settings::DatabaseSettings};
use shared::{logger, settings};
use sqlx::{Pool, Postgres};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    logger::initialise();
    let database_settings = DatabaseSettings::new()?;
    let pool = db::create_connection_pool(&database_settings).await?;
    initialise_roles(&pool).await?;
    run_migrations(&pool).await?;
    Ok(())
}

pub async fn initialise_roles(pool: &Pool<Postgres>) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"
        SELECT
            SET_CONFIG('db_init.appuser_username', $1, TRUE),
            SET_CONFIG('db_init.appuser_password', $2, TRUE)
        "#,
    )
    .bind(settings::read_secret("postgres_appuser_username")?)
    .bind(settings::read_secret("postgres_appuser_password")?)
    .execute(&mut *tx)
    .await?;

    sqlx::raw_sql(include_str!("./init.sql"))
        .execute(&mut *tx)
        .await
        .context("failed to initialise database")?;
    tx.commit().await?;
    Ok(())
}

pub async fn run_migrations(pool: &Pool<Postgres>) -> anyhow::Result<()> {
    MIGRATOR.run(pool).await.context("failed to run migrations")
}
