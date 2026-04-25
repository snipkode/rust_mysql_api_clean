use sqlx::MySqlPool;

use crate::{
    models::user::{CreateUserRequest, UpdateUserRequest, User},
    repositories::user_repository,
};

pub async fn get_users(pool: &MySqlPool) -> Result<Vec<User>, String> {
    user_repository::find_all(pool)
        .await
        .map_err(|err| err.to_string())
}

pub async fn get_user_by_id(pool: &MySqlPool, id: i32) -> Result<Option<User>, String> {
    user_repository::find_by_id(pool, id)
        .await
        .map_err(|err| err.to_string())
}

pub async fn create_user(pool: &MySqlPool, payload: CreateUserRequest) -> Result<u64, String> {
    validate_user_input(&payload.name, &payload.email)?;

    user_repository::create(pool, payload)
        .await
        .map_err(|err| err.to_string())
}

pub async fn update_user(
    pool: &MySqlPool,
    id: i32,
    payload: UpdateUserRequest,
) -> Result<bool, String> {
    validate_user_input(&payload.name, &payload.email)?;

    let rows = user_repository::update(pool, id, payload)
        .await
        .map_err(|err| err.to_string())?;

    Ok(rows > 0)
}

pub async fn delete_user(pool: &MySqlPool, id: i32) -> Result<bool, String> {
    let rows = user_repository::delete(pool, id)
        .await
        .map_err(|err| err.to_string())?;

    Ok(rows > 0)
}

fn validate_user_input(name: &str, email: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Nama tidak boleh kosong".to_string());
    }

    if email.trim().is_empty() || !email.contains('@') {
        return Err("Email tidak valid".to_string());
    }

    Ok(())
}
