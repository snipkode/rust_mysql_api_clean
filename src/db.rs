use sqlx::{mysql::MySqlPoolOptions, MySqlPool};

pub async fn create_pool(database_url: &str) -> MySqlPool {
    MySqlPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Gagal connect ke MySQL")
}
