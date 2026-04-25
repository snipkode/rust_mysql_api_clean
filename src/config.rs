#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub app_host: String,
    pub app_port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL belum diset. Copy .env.example menjadi .env lalu sesuaikan.");

        let app_host = std::env::var("APP_HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let app_port = std::env::var("APP_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .expect("APP_PORT harus berupa angka");

        Self {
            database_url,
            app_host,
            app_port,
        }
    }
}
