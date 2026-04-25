mod app;
mod config;
mod db;

mod handlers {
    pub mod user_handler;
}

mod models {
    pub mod user;
}

mod repositories {
    pub mod user_repository;
}

mod routes {
    pub mod user_routes;
}

mod services {
    pub mod user_service;
}

use std::net::SocketAddr;

use config::Config;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let config = Config::from_env();
    let pool = db::create_pool(&config.database_url).await;
    let app = app::create_app(pool);

    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port)
        .parse()
        .expect("APP_HOST atau APP_PORT tidak valid");

    println!("Server jalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Gagal bind server");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
