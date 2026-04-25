use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};

use crate::{
    app::AppState,
    models::user::{CreateUserRequest, UpdateUserRequest},
    services::user_service,
};

pub async fn get_users(State(state): State<AppState>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match user_service::get_users(&state.db).await {
        Ok(users) => Ok(Json(json!({ "data": users }))),
        Err(err) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )),
    }
}

pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match user_service::get_user_by_id(&state.db, id).await {
        Ok(Some(user)) => Ok(Json(json!({ "data": user }))),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "User tidak ditemukan" })),
        )),
        Err(err) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )),
    }
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    match user_service::create_user(&state.db, payload).await {
        Ok(id) => Ok((
            StatusCode::CREATED,
            Json(json!({ "message": "User berhasil dibuat", "id": id })),
        )),
        Err(err) => Err((StatusCode::BAD_REQUEST, Json(json!({ "error": err })))),
    }
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match user_service::update_user(&state.db, id, payload).await {
        Ok(true) => Ok(Json(json!({ "message": "User berhasil diupdate" }))),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "User tidak ditemukan" })),
        )),
        Err(err) => Err((StatusCode::BAD_REQUEST, Json(json!({ "error": err })))),
    }
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match user_service::delete_user(&state.db, id).await {
        Ok(true) => Ok(Json(json!({ "message": "User berhasil dihapus" }))),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "User tidak ditemukan" })),
        )),
        Err(err) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )),
    }
}
