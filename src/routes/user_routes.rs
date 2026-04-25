use axum::{
    routing::{delete, get, post, put},
    Router,
};

use crate::{app::AppState, handlers::user_handler};

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/users", get(user_handler::get_users))
        .route("/users", post(user_handler::create_user))
        .route("/users/{id}", get(user_handler::get_user_by_id))
        .route("/users/{id}", put(user_handler::update_user))
        .route("/users/{id}", delete(user_handler::delete_user))
}
