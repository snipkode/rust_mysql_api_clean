use axum::Router;
use sqlx::MySqlPool;

use crate::routes::user_routes::user_routes;

#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
}

pub fn create_app(db: MySqlPool) -> Router {
    let state = AppState { db };

    Router::new()
        .merge(user_routes())
        .with_state(state)
}
